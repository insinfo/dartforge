//! A repeated `this` becomes a local (`docs/JS-PRODUCAO-TAMANHO.md` §8.4).
//!
//! Methods in the DDC contract cite `this` many times (`this.x`, `this[s]`,
//! `S.new.call(this, …)`), and a minifier cannot shorten `this`. `dart2js`
//! keeps the receiver in a one-letter local (`var s=this`) in the methods
//! that use it a lot (`ssa/codegen.dart`, the receiver variable `s`). Here:
//! in a (non-arrow) function whose body cites `this` `k` times with
//! `3k > 11` (each citation then costs 1 byte instead of 4, against the ~11
//! of the declaration), the body gets `let t$this = this;` at the start and
//! each of its `this` (including inside arrows, which inherit the same
//! `this`) becomes `t$this`, which the renaming shortens.
//!
//! Left as they are: a class `constructor` (before `super()` the `this` does
//! not exist), bodies with directives, and the `this` of class field
//! initializers, which is not the enclosing function's.
//!
//! Also left as they are: the Dart constructors, recognized by the shape of
//! the statement, `(… = function(…) {…}).prototype = …;` or
//! `f(…, function(…) {…}).prototype = …;` (`C.n = …`,
//! `dart.defineValue(C, "n", …)`, `M[dart.mixinNew] = …`). V8 sizes the
//! objects a constructor makes by the `this.x = …` stores it counts in the
//! source of the function and of the functions of its `[[Prototype]]` chain
//! (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.30), which for a Dart constructor is
//! only itself; a store through a local (`t$this.x = …`) is not counted, and
//! the fields past the estimate go to a separate store. Only the function
//! `new` runs gains; the others of that shape (superclass constructors run by
//! `.call(this)`, `dart.mixinNew`) just keep their bytes.
//! `DARTFORGE_JSPROD_CONSTRUCTOR_THIS=0` aliases them too.

use oxc_ast::ast::{
    Class, Expression, ExpressionStatement, Function, MethodDefinition, MethodDefinitionKind,
    ThisExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_syntax::scope::ScopeFlags;

struct Frame {
    /// The body (`{` … `}`); `None` when the function cannot receive the
    /// local.
    body: Option<(u32, u32)>,
    uses: Vec<(u32, u32)>,
}

struct Collector {
    stack: Vec<Frame>,
    next_is_constructor: bool,
    edits: Vec<(u32, u32, &'static str)>,
    /// Starts of the Dart constructor functions ([`dart_constructor`]);
    /// `None` when they are aliased like any function.
    constructors: Option<rustc_hash::FxHashSet<u32>>,
}

/// The function of a Dart constructor statement:
/// `(… = function(…) {…}).prototype = …;` (`C.n = …`) or
/// `f(…, function(…) {…}).prototype = …;` (`dart.defineValue(C, "n", …)`).
fn dart_constructor(it: &ExpressionStatement<'_>) -> Option<u32> {
    let Expression::AssignmentExpression(a) = &it.expression else {
        return None;
    };
    let oxc_ast::ast::AssignmentTarget::StaticMemberExpression(left) = &a.left else {
        return None;
    };
    if left.property.name != "prototype" {
        return None;
    }
    let function = match left.object.without_parentheses() {
        Expression::AssignmentExpression(inner) => &inner.right,
        Expression::CallExpression(call) => call.arguments.last()?.as_expression()?,
        _ => return None,
    };
    match function {
        Expression::FunctionExpression(f) => Some(f.span.start),
        _ => None,
    }
}

impl<'a> Visit<'a> for Collector {
    fn visit_expression_statement(&mut self, it: &ExpressionStatement<'a>) {
        if let Some(set) = self.constructors.as_mut()
            && let Some(start) = dart_constructor(it)
        {
            set.insert(start);
        }
        walk::walk_expression_statement(self, it);
    }
    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        if it.kind == MethodDefinitionKind::Constructor {
            self.next_is_constructor = true;
        }
        walk::walk_method_definition(self, it);
        self.next_is_constructor = false;
    }
    fn visit_class(&mut self, it: &Class<'a>) {
        // Barrier: the `this` of a class field is not the outer function's.
        self.stack.push(Frame {
            body: None,
            uses: Vec::new(),
        });
        walk::walk_class(self, it);
        self.stack.pop();
    }
    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        let constructor = std::mem::take(&mut self.next_is_constructor)
            || self
                .constructors
                .as_ref()
                .is_some_and(|set| set.contains(&it.span.start));
        let body = it
            .body
            .as_ref()
            .filter(|b| b.directives.is_empty() && !constructor)
            .map(|b| (b.span.start, b.span.end));
        self.stack.push(Frame {
            body,
            uses: Vec::new(),
        });
        walk::walk_function(self, it, flags);
        let q = self.stack.pop().unwrap_or(Frame {
            body: None,
            uses: Vec::new(),
        });
        if let Some((start, end)) = q.body {
            // Only the `this` of the body: the one in the parameters (default
            // value) runs before the declaration.
            let uses: Vec<(u32, u32)> = q
                .uses
                .into_iter()
                .filter(|(a, _)| *a > start && *a < end)
                .collect();
            if 3 * uses.len() > 11 {
                self.edits
                    .push((start + 1, start + 1, "let t$this = this;"));
                for (a, b) in uses {
                    self.edits.push((a, b, "t$this"));
                }
            }
        }
    }
    fn visit_this_expression(&mut self, it: &ThisExpression) {
        if let Some(q) = self.stack.last_mut() {
            q.uses.push((it.span.start, it.span.end));
        }
    }
}

/// Rewrites the text (`source`, already wrapped in the IIFE). Returns the
/// text as it came if it cannot be parsed.
pub fn apply(source: &str) -> String {
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, source, oxc_span::SourceType::cjs()).parse();
    if !parsed.diagnostics.is_empty() {
        return source.to_string();
    }
    let mut c = Collector {
        stack: Vec::new(),
        next_is_constructor: false,
        edits: Vec::new(),
        constructors: std::env::var("DARTFORGE_JSPROD_CONSTRUCTOR_THIS")
            .map_or(true, |v| v != "0")
            .then(rustc_hash::FxHashSet::default),
    };
    c.visit_program(&parsed.program);
    if c.edits.is_empty() {
        return source.to_string();
    }
    c.edits.sort_by_key(|t| (t.0, t.1));
    let mut out = String::with_capacity(source.len());
    let mut pos = 0usize;
    for (a, b, new) in c.edits {
        let (a, b) = (a as usize, b as usize);
        if a < pos {
            continue;
        }
        out.push_str(&source[pos..a]);
        out.push_str(new);
        pos = b;
    }
    out.push_str(&source[pos..]);
    out
}

#[cfg(test)]
mod tests {
    use super::apply;

    #[test]
    fn four_citations_become_a_local() {
        let s = apply(
            "(function () { function f() { return this.a + this.b + this.c + (() => this.d)(); } })();",
        );
        assert!(s.contains("let t$this = this;"), "{s}");
        assert_eq!(s.matches("this").count(), 1 + 5, "{s}");
        assert!(s.contains("t$this.d"), "{s}");
    }

    #[test]
    fn few_citations_constructor_and_field_stay() {
        let few = "(function () { function f() { return this.a + this.b + this.c; } })();";
        assert_eq!(apply(few), few);
        let constructor = "(function () { class A extends B { constructor() { super(); this.a = this.b = this.c = this.d = 1; } } })();";
        assert_eq!(apply(constructor), constructor);
        let field = "(function () { class A { x = this.a + this.b + this.c + this.d; } })();";
        assert_eq!(apply(field), field);
    }

    #[test]
    fn dart_constructors_keep_this() {
        let plain = "(function () { (C.n = function(a) { this.a = a; this.b = 1; this.c = 2; this.d = 3; }).prototype = C.prototype; })();";
        assert_eq!(apply(plain), plain);
        let defined = "(function () { dart.defineValue(C, \"length\", function() { this.a = this.b = this.c = this.d = 1; }).prototype = C.prototype; })();";
        assert_eq!(apply(defined), defined);
        // A method assigned the same way, without `.prototype`, is aliased.
        let method =
            "(function () { C.m = function() { return this.a + this.b + this.c + this.d; }; })();";
        assert!(apply(method).contains("let t$this = this;"));
        // Inside a constructor: an arrow keeps `this` (it is the
        // constructor's), a nested function is aliased on its own.
        let nested = "(function () { (C.n = function() { this.a = () => this.b + this.c + this.d + this.e; this.f = function() { return this.g + this.h + this.i + this.j; }; }).prototype = C.prototype; })();";
        let out = apply(nested);
        assert!(out.contains("this.a = () => this.b"), "{out}");
        assert_eq!(out.matches("let t$this = this;").count(), 1, "{out}");
        assert!(out.contains("return t$this.g + t$this.h"), "{out}");
    }
}
