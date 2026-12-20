//! When two rules are the same, for the minifier (`Equal` and `Hash` of
//! `internal/css_ast`). The official compiler compares rules only when their
//! hashes are equal: [`hash`] reads the same parts as its hash does, so that the
//! same rules are compared.

use std::hash::{Hash, Hasher};

use rustc_hash::{FxHashMap, FxHasher};

use super::ast::*;
use super::lexer::T;

/// How URLs are compared: by their import record in one file, and by the URL
/// itself between files.
#[derive(Clone, Copy)]
pub(crate) struct Urls<'a> {
    pub records: &'a [ImportRecord],
    pub between_files: bool,
}

impl Urls<'_> {
    fn token(self, a: &Token, b: &Token) -> bool {
        if (a.kind, &a.text, a.whitespace) != (b.kind, &b.text, b.whitespace) {
            return false;
        }
        if a.kind == T::Url
            && a.record != b.record
            && (!self.between_files || self.records[a.record].path != self.records[b.record].path)
        {
            return false;
        }
        match (&a.children, &b.children) {
            (None, None) => true,
            (Some(a), Some(b)) => self.tokens(a, b),
            _ => false,
        }
    }

    pub fn tokens(self, a: &[Token], b: &[Token]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.token(a, b))
    }

    fn optional_tokens(self, a: &Option<Vec<Token>>, b: &Option<Vec<Token>>) -> bool {
        self.tokens(
            a.as_deref().unwrap_or_default(),
            b.as_deref().unwrap_or_default(),
        )
    }

    pub fn rules(self, a: &[Rule], b: &[Rule]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.rule(&a.data, &b.data))
    }

    fn optional_rules(self, a: &Option<Vec<Rule>>, b: &Option<Vec<Rule>>) -> bool {
        self.rules(
            a.as_deref().unwrap_or_default(),
            b.as_deref().unwrap_or_default(),
        )
    }

    pub fn rule(self, a: &R, b: &R) -> bool {
        match (a, b) {
            (R::AtCharset(a), R::AtCharset(b)) => a == b,
            (
                R::AtKeyframes {
                    at_token,
                    name,
                    blocks,
                    ..
                },
                R::AtKeyframes {
                    at_token: at_token_b,
                    name: name_b,
                    blocks: blocks_b,
                    ..
                },
            ) => {
                equal_fold(at_token, at_token_b)
                    && name == name_b
                    && blocks.len() == blocks_b.len()
                    && blocks
                        .iter()
                        .zip(blocks_b)
                        .all(|(a, b)| a.selectors == b.selectors && self.rules(&a.rules, &b.rules))
            }
            (
                R::KnownAt {
                    at_token,
                    prelude,
                    rules,
                    ..
                },
                R::KnownAt {
                    at_token: at_token_b,
                    prelude: prelude_b,
                    rules: rules_b,
                    ..
                },
            ) => {
                equal_fold(at_token, at_token_b)
                    && self.tokens(prelude, prelude_b)
                    && self.optional_rules(rules, rules_b)
            }
            (
                R::UnknownAt {
                    at_token,
                    prelude,
                    block,
                },
                R::UnknownAt {
                    at_token: at_token_b,
                    prelude: prelude_b,
                    block: block_b,
                },
            ) => {
                equal_fold(at_token, at_token_b)
                    && self.tokens(prelude, prelude_b)
                    && self.optional_tokens(block, block_b)
            }
            (
                R::Selector {
                    selectors, rules, ..
                },
                R::Selector {
                    selectors: selectors_b,
                    rules: rules_b,
                    ..
                },
            ) => self.selector_lists(selectors, selectors_b) && self.rules(rules, rules_b),
            (
                R::Qualified { prelude, rules, .. },
                R::Qualified {
                    prelude: prelude_b,
                    rules: rules_b,
                    ..
                },
            ) => self.tokens(prelude, prelude_b) && self.rules(rules, rules_b),
            (R::Declaration(a), R::Declaration(b)) => {
                a.key_text == b.key_text
                    && self.tokens(&a.value, &b.value)
                    && a.important == b.important
            }
            (R::BadDeclaration(a), R::BadDeclaration(b)) => self.tokens(a, b),
            (R::Comment(a), R::Comment(b)) => a == b,
            (
                R::AtMedia { queries, rules, .. },
                R::AtMedia {
                    queries: queries_b,
                    rules: rules_b,
                    ..
                },
            ) => self.queries(queries, queries_b) && self.rules(rules, rules_b),
            (
                R::AtScope {
                    start, end, rules, ..
                },
                R::AtScope {
                    start: start_b,
                    end: end_b,
                    rules: rules_b,
                    ..
                },
            ) => {
                let list = |l: &Option<Vec<ComplexSelector>>| l.clone().unwrap_or_default();
                self.selector_lists(&list(start), &list(start_b))
                    && self.selector_lists(&list(end), &list(end_b))
                    && self.rules(rules, rules_b)
            }
            // esbuild 0.28.2 never finds two `@layer` rules equal, nor two
            // `@import` rules.
            _ => false,
        }
    }

    pub fn queries(self, a: &[MediaQuery], b: &[MediaQuery]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.query(&a.data, &b.data))
    }

    fn query(self, a: &MQ, b: &MQ) -> bool {
        match (a, b) {
            (
                MQ::Type { op, name, and },
                MQ::Type {
                    op: op_b,
                    name: name_b,
                    and: and_b,
                },
            ) => {
                op == op_b
                    && name == name_b
                    && match (and, and_b) {
                        (None, None) => true,
                        (Some(a), Some(b)) => self.query(&a.data, &b.data),
                        _ => false,
                    }
            }
            (MQ::Not(a), MQ::Not(b)) => self.query(&a.data, &b.data),
            (
                MQ::Binary { is_or, terms },
                MQ::Binary {
                    is_or: is_or_b,
                    terms: terms_b,
                },
            ) => is_or == is_or_b && self.queries(terms, terms_b),
            (MQ::Tokens(a), MQ::Tokens(b)) => self.tokens(a, b),
            (
                MQ::Plain { name, value },
                MQ::Plain {
                    name: name_b,
                    value: value_b,
                },
            ) => name == name_b && self.optional_tokens(value, value_b),
            (
                MQ::Range {
                    before,
                    before_cmp,
                    name,
                    after_cmp,
                    after,
                    ..
                },
                MQ::Range {
                    before: before_b,
                    before_cmp: before_cmp_b,
                    name: name_b,
                    after_cmp: after_cmp_b,
                    after: after_b,
                    ..
                },
            ) => {
                (before_cmp, after_cmp, name) == (before_cmp_b, after_cmp_b, name_b)
                    && self.tokens(before, before_b)
                    && self.tokens(after, after_b)
            }
            _ => false,
        }
    }

    pub fn selector_lists(self, a: &[ComplexSelector], b: &[ComplexSelector]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.selector(a, b))
    }

    pub fn selector(self, a: &ComplexSelector, b: &ComplexSelector) -> bool {
        a.0.len() == b.0.len()
            && a.0.iter().zip(&b.0).all(|(a, b)| {
                a.nesting_locs.len() == b.nesting_locs.len()
                    && a.combinator == b.combinator
                    && match (&a.type_selector, &b.type_selector) {
                        (None, None) => true,
                        (Some(a), Some(b)) => namespaced_names_equal(a, b),
                        _ => false,
                    }
                    && a.subclasses.len() == b.subclasses.len()
                    && a.subclasses
                        .iter()
                        .zip(&b.subclasses)
                        .all(|(a, b)| self.subclass(&a.data, &b.data))
            })
    }

    fn subclass(self, a: &SS, b: &SS) -> bool {
        match (a, b) {
            (SS::Hash(a), SS::Hash(b)) | (SS::Class(a), SS::Class(b)) => a == b,
            (
                SS::Attribute {
                    name,
                    op,
                    value,
                    modifier,
                },
                SS::Attribute {
                    name: name_b,
                    op: op_b,
                    value: value_b,
                    modifier: modifier_b,
                },
            ) => {
                namespaced_names_equal(name, name_b)
                    && op == op_b
                    && value == value_b
                    && modifier == modifier_b
            }
            (
                SS::Pseudo {
                    name,
                    args,
                    is_element,
                },
                SS::Pseudo {
                    name: name_b,
                    args: args_b,
                    is_element: is_element_b,
                },
            ) => name == name_b && self.optional_tokens(args, args_b) && is_element == is_element_b,
            (
                SS::PseudoList {
                    kind,
                    selectors,
                    index,
                },
                SS::PseudoList {
                    kind: kind_b,
                    selectors: selectors_b,
                    index: index_b,
                },
            ) => {
                kind == kind_b
                    && (&index.a, &index.b) == (&index_b.a, &index_b.b)
                    && self.selector_lists(selectors, selectors_b)
            }
            _ => false,
        }
    }
}

/// As esbuild, which compares the prefix of one with the name of the other.
fn namespaced_names_equal(a: &NamespacedName, b: &NamespacedName) -> bool {
    a.name == b.name
        && a.prefix.is_some() == b.prefix.is_some()
        && match &a.prefix {
            Some(prefix) if b.prefix.is_some() => *prefix == b.name,
            _ => true,
        }
}

/// What the official compiler hashes of a rule; `None` for a rule that is never
/// removed as a duplicate.
pub(crate) fn hash(rule: &R) -> Option<u64> {
    if matches!(rule, R::AtImport { .. }) {
        return None;
    }
    let mut h = FxHasher::default();
    hash_rule(rule, &mut h);
    Some(h.finish())
}

fn hash_rule(rule: &R, h: &mut FxHasher) {
    match rule {
        R::AtCharset(encoding) => (1u8, encoding).hash(h),
        R::AtImport { .. } => 0u8.hash(h),
        R::AtKeyframes {
            at_token, blocks, ..
        } => {
            (2u8, at_token, blocks.len()).hash(h);
            for block in blocks {
                block.selectors.hash(h);
                hash_rules(&block.rules, h);
            }
        }
        R::KnownAt {
            at_token,
            prelude,
            rules,
            ..
        } => {
            (3u8, at_token).hash(h);
            hash_tokens(prelude, h);
            hash_rules(rules.as_deref().unwrap_or_default(), h);
        }
        R::UnknownAt {
            at_token,
            prelude,
            block,
        } => {
            (4u8, at_token).hash(h);
            hash_tokens(prelude, h);
            hash_tokens(block.as_deref().unwrap_or_default(), h);
        }
        R::Selector {
            selectors, rules, ..
        } => {
            (5u8, selectors.len()).hash(h);
            hash_selectors(selectors, h);
            hash_rules(rules, h);
        }
        R::Qualified { prelude, rules, .. } => {
            6u8.hash(h);
            hash_tokens(prelude, h);
            hash_rules(rules, h);
        }
        R::Declaration(d) => {
            if d.key.is_empty() {
                (if d.important { 7u8 } else { 8u8 }, &d.key_text).hash(h);
            } else {
                (if d.important { 9u8 } else { 10u8 }, d.key).hash(h);
            }
            hash_tokens(&d.value, h);
        }
        R::BadDeclaration(tokens) => {
            7u8.hash(h);
            hash_tokens(tokens, h);
        }
        R::Comment(text) => (8u8, text).hash(h),
        R::AtLayer { names, rules, .. } => {
            (9u8, names).hash(h);
            hash_rules(rules.as_deref().unwrap_or_default(), h);
        }
        R::AtMedia { queries, rules, .. } => {
            10u8.hash(h);
            hash_queries(queries, h);
            hash_rules(rules, h);
        }
        R::AtScope {
            start, end, rules, ..
        } => {
            11u8.hash(h);
            hash_selectors(start.as_deref().unwrap_or_default(), h);
            hash_selectors(end.as_deref().unwrap_or_default(), h);
            hash_rules(rules, h);
        }
    }
}

fn hash_rules(rules: &[Rule], h: &mut FxHasher) {
    rules.len().hash(h);
    for rule in rules {
        match hash(&rule.data) {
            Some(value) => value.hash(h),
            None => 0u64.hash(h),
        }
    }
}

fn hash_tokens(tokens: &[Token], h: &mut FxHasher) {
    tokens.len().hash(h);
    for t in tokens {
        (t.kind as u8).hash(h);
        if t.kind != T::Url {
            t.text.hash(h);
        }
        if let Some(children) = &t.children {
            hash_tokens(children, h);
        }
    }
}

fn hash_selectors(selectors: &[ComplexSelector], h: &mut FxHasher) {
    for complex in selectors {
        complex.0.len().hash(h);
        for sel in &complex.0 {
            sel.type_selector.as_ref().map(|t| &t.name.text).hash(h);
            sel.subclasses.len().hash(h);
            for ss in &sel.subclasses {
                hash_subclass(&ss.data, h);
            }
            sel.combinator.hash(h);
        }
    }
}

fn hash_subclass(ss: &SS, h: &mut FxHasher) {
    match ss {
        SS::Hash(_) => 1u8.hash(h),
        SS::Class(_) => 2u8.hash(h),
        SS::Attribute {
            name, op, value, ..
        } => (3u8, &name.name.text, op, value).hash(h),
        SS::Pseudo { name, args, .. } => {
            (4u8, name).hash(h);
            hash_tokens(args.as_deref().unwrap_or_default(), h);
        }
        SS::PseudoList {
            kind,
            selectors,
            index,
        } => {
            (5u8, *kind as u8, &index.a, &index.b).hash(h);
            hash_selectors(selectors, h);
        }
    }
}

fn hash_queries(queries: &[MediaQuery], h: &mut FxHasher) {
    queries.len().hash(h);
    for q in queries {
        hash_query(&q.data, h);
    }
}

fn hash_query(q: &MQ, h: &mut FxHasher) {
    match q {
        MQ::Type { op, name, and } => {
            (0u8, *op as u8, name).hash(h);
            if let Some(and) = and {
                hash_query(&and.data, h);
            }
        }
        MQ::Not(inner) => {
            1u8.hash(h);
            hash_query(&inner.data, h);
        }
        MQ::Binary { is_or, terms } => {
            (2u8, is_or).hash(h);
            hash_queries(terms, h);
        }
        MQ::Tokens(tokens) => {
            3u8.hash(h);
            hash_tokens(tokens, h);
        }
        MQ::Plain { name, value } => {
            (4u8, name).hash(h);
            hash_tokens(value.as_deref().unwrap_or_default(), h);
        }
        MQ::Range {
            before,
            before_cmp,
            name,
            after_cmp,
            after,
            ..
        } => {
            (5u8, *before_cmp as u8, name, *after_cmp as u8).hash(h);
            hash_tokens(before, h);
            hash_tokens(after, h);
        }
    }
}

/// Removes duplicate rules, keeping the last one, and rules whose selectors
/// match nothing (`DeadRuleRemover`). The linker gives it the files from the
/// last one to the first one.
#[derive(Default)]
pub(crate) struct DeadRuleRemover {
    entries: FxHashMap<u64, Vec<(R, usize)>>,
    calls: usize,
}

impl DeadRuleRemover {
    pub fn remove(&mut self, rules: Vec<Rule>, records: &[ImportRecord]) -> Vec<Rule> {
        let call = self.calls;
        self.calls += 1;
        let mut kept = Vec::with_capacity(rules.len());
        'rules: for rule in rules.into_iter().rev() {
            if let R::Selector { selectors, .. } = &rule.data
                && all_selectors_are_dead(selectors)
            {
                continue;
            }
            if let Some(hash) = hash(&rule.data) {
                let entry = self.entries.entry(hash).or_default();
                for (current, other_call) in entry.iter() {
                    let urls = Urls {
                        records,
                        between_files: *other_call != call,
                    };
                    if urls.rule(&rule.data, current) {
                        continue 'rules;
                    }
                }
                entry.push((rule.data.clone(), call));
            }
            kept.push(rule);
        }
        kept.reverse();
        kept
    }
}

fn all_selectors_are_dead(selectors: &[ComplexSelector]) -> bool {
    selectors.iter().all(|sel| {
        sel.0.iter().any(|compound| {
            compound.subclasses.iter().any(|ss| {
                matches!(&ss.data, SS::PseudoList { kind: PseudoClass::Is | PseudoClass::Where, selectors, .. } if selectors.is_empty())
            })
        })
    })
}
