//! Which directives and pipes only `@defer` blocks use.

use super::view::{Matcher, Target};
use crate::emit::CompilationScope;
use crate::template::ast::{Defer, Node};

/// The directives and pipes of a scope, by index.
#[derive(Default)]
pub(crate) struct Used {
    pub directives: Vec<usize>,
    pub pipes: Vec<usize>,
}

/// What the template of a component uses.
#[derive(Default)]
pub(crate) struct DeferUsage {
    /// Used outside the main content of every `@defer` block.
    pub eager: Used,
    /// Used by the main content of each `@defer` block.
    pub blocks: Vec<(*const Defer, Used)>,
}

/// Analyzes a template. `None` when it has no `@defer` block.
pub(super) fn analyze(nodes: &[Node], scope: &CompilationScope) -> Option<DeferUsage> {
    let matcher = Matcher::new(scope);
    let mut blocks = Vec::new();
    collect_blocks(nodes, &mut blocks);
    if blocks.is_empty() {
        return None;
    }
    let used = |nodes: &[Node]| {
        let mut out = Used::default();
        visit(nodes, scope, &matcher, &mut out);
        out
    };
    Some(DeferUsage {
        eager: used(nodes),
        blocks: blocks
            .into_iter()
            .map(|d| (std::ptr::from_ref(d), used(&d.children)))
            .collect(),
    })
}

fn collect_blocks<'a>(nodes: &'a [Node], out: &mut Vec<&'a Defer>) {
    for n in nodes {
        if let Node::Defer(d) = n {
            out.push(d);
        }
        n.child_lists(|children| collect_blocks(children, out));
    }
}

fn add(list: &mut Vec<usize>, i: usize) {
    if !list.contains(&i) {
        list.push(i);
    }
}

fn visit(nodes: &[Node], scope: &CompilationScope, matcher: &Matcher, out: &mut Used) {
    for n in nodes {
        n.expressions(&mut |e| {
            e.walk(&mut |a| {
                if let crate::expr::Ast::Pipe { name, .. } = a
                    && let Some(i) = scope.pipes.iter().position(|(n, _)| n == name)
                {
                    add(&mut out.pipes, i);
                }
            });
        });
        let target = match n {
            Node::Element(e) => Some(Target::Element(e)),
            Node::Template(t) => Some(Target::Template(t)),
            _ => None,
        };
        if let Some(t) = target {
            matcher
                .matches(t)
                .into_iter()
                .for_each(|d| add(&mut out.directives, d));
        }
        match n {
            // The main content loads later; the other branches do not.
            Node::Defer(d) => {
                for b in [&d.placeholder, &d.loading, &d.error].into_iter().flatten() {
                    visit(&b.children, scope, matcher, out);
                }
            }
            n => n.child_lists(|children| visit(children, scope, matcher, out)),
        }
    }
}
