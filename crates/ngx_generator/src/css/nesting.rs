//! Writes nested rules as rules of the top level, for the browsers that do not
//! have them (`internal/css_parser/css_nesting.go`).

use super::ast::*;
use super::compat::feature;
use super::parser::Parser;

/// What replaces each `&`, by its place.
type Replacement<'r> = dyn FnMut(usize) -> ComplexSelector + 'r;

struct Context<'c> {
    with_pseudo: &'c [ComplexSelector],
    /// Without the selectors that have pseudo-elements: `&` does not stand for
    /// them.
    no_pseudo: &'c [ComplexSelector],
    lowered: &'c mut Vec<Rule>,
    /// Whether there was a style rule, even if it was empty.
    had_style_rules: bool,
}

/// The limit of the terms of the selectors of a rule.
const MAX_TERMS: usize = 0xFF00;

fn term_count(selectors: &[ComplexSelector]) -> usize {
    let subclasses = selectors
        .iter()
        .flat_map(|s| &s.0)
        .flat_map(|s| &s.subclasses);
    subclasses
        .map(|ss| match &ss.data {
            SS::PseudoList { selectors, .. } => 1 + term_count(selectors),
            _ => 1,
        })
        .sum()
}

fn is_pseudo_class(selectors: Vec<ComplexSelector>, start: usize) -> SubclassSelector {
    SubclassSelector {
        data: SS::PseudoList {
            kind: PseudoClass::Is,
            selectors,
            index: NthIndex::default(),
        },
        start,
    }
}

impl Parser<'_> {
    /// Adds `rule` to `results`, without nested rules.
    pub fn lower_nesting(&mut self, rule: Rule, results: &mut Vec<Rule>) {
        let loc = rule.loc;
        let data = match rule.data {
            R::Selector {
                selectors,
                rules,
                close,
            } => {
                // At the top level `&` is `:scope`.
                let mut scope = |loc| {
                    let data = SS::Pseudo {
                        name: "scope".to_string(),
                        args: None,
                        is_element: false,
                    };
                    let subclass = SubclassSelector { data, start: loc };
                    ComplexSelector(vec![CompoundSelector {
                        subclasses: vec![subclass],
                        ..CompoundSelector::default()
                    }])
                };
                let mut with_pseudo = Vec::new();
                let mut no_pseudo = Vec::new();
                for mut sel in selectors {
                    let uses_pseudo_element = sel.uses_pseudo_element();
                    let lowered = self.substitute(&mut sel, &mut scope);
                    if !uses_pseudo_element {
                        no_pseudo.push(lowered.clone());
                    }
                    with_pseudo.push(lowered);
                }
                // The rule comes before the nested ones.
                let start = results.len();
                results.push(Rule::new(loc, R::Comment(String::new())));
                let mut context = Context {
                    with_pseudo: &with_pseudo,
                    no_pseudo: &no_pseudo,
                    lowered: results,
                    had_style_rules: false,
                };
                let rules = self.lower_children(rules, &mut context);
                if rules.is_empty() {
                    results.remove(start);
                } else {
                    results[start].data = R::Selector {
                        selectors: with_pseudo,
                        rules,
                        close,
                    };
                }
                return;
            }
            R::KnownAt {
                at_token,
                prelude,
                rules,
                close,
            } => R::KnownAt {
                at_token,
                prelude,
                rules: self.lower_block(rules),
                close,
            },
            R::AtLayer {
                names,
                rules,
                close,
            } => R::AtLayer {
                names,
                rules: self.lower_block(rules),
                close,
            },
            R::AtMedia {
                queries,
                rules,
                close,
            } => R::AtMedia {
                queries,
                rules: self.lower_all(rules),
                close,
            },
            data => data,
        };
        results.push(Rule::new(loc, data));
    }

    fn lower_all(&mut self, rules: Vec<Rule>) -> Vec<Rule> {
        let mut out = Vec::new();
        for rule in rules {
            self.lower_nesting(rule, &mut out);
        }
        out
    }

    fn lower_block(&mut self, rules: Option<Vec<Rule>>) -> Option<Vec<Rule>> {
        let rules = rules.filter(|r| !r.is_empty())?;
        Some(self.lower_all(rules))
    }

    /// Lowers the rules in a style rule, and returns those that stay in it.
    fn lower_children(&mut self, rules: Vec<Rule>, context: &mut Context) -> Vec<Rule> {
        rules
            .into_iter()
            .filter_map(|rule| self.lower_child(rule, context))
            .collect()
    }

    fn expansion_error(&mut self, loc: usize, n: usize) {
        let text = format!(
            "CSS nesting is causing too much expansion (CSS nesting expansion was terminated because a \
             rule was generated with {n} selectors. This limit exists to prevent using too much time \
             and/or memory. Please change your CSS to use fewer levels of nesting.)"
        );
        self.log.error(loc, text);
    }

    fn lower_child(&mut self, rule: Rule, context: &mut Context) -> Option<Rule> {
        let loc = rule.loc;
        match rule.data {
            R::Selector {
                selectors,
                rules,
                close,
            } => {
                let selectors = self.nested_selectors(loc, selectors, context.no_pseudo)?;
                let data = R::Selector {
                    selectors,
                    rules,
                    close,
                };
                let rule = Rule::new(loc, data);
                self.lower_nesting(rule, context.lowered);
                context.had_style_rules = true;
            }
            R::KnownAt {
                at_token,
                prelude,
                rules,
                close,
            } => {
                let (rules, _) = self.lower_at_rule(loc, rules.unwrap_or_default(), context);
                if !rules.is_empty() {
                    let data = R::KnownAt {
                        at_token,
                        prelude,
                        rules: Some(rules),
                        close,
                    };
                    context.lowered.push(Rule::new(loc, data));
                }
            }
            R::AtMedia {
                queries,
                rules,
                close,
            } => {
                let (rules, _) = self.lower_at_rule(loc, rules, context);
                if !rules.is_empty() {
                    let data = R::AtMedia {
                        queries,
                        rules,
                        close,
                    };
                    context.lowered.push(Rule::new(loc, data));
                }
            }
            // An empty layer still has an effect.
            R::AtLayer {
                names,
                rules,
                close,
            } => {
                let (rules, had_style_rules) =
                    self.lower_at_rule(loc, rules.unwrap_or_default(), context);
                let rules = Some(rules).filter(|r| !r.is_empty() || had_style_rules);
                let data = R::AtLayer {
                    names,
                    rules,
                    close,
                };
                context.lowered.push(Rule::new(loc, data));
            }
            data => return Some(Rule::new(loc, data)),
        }
        None
    }

    /// The rules of an at-rule in a style rule: its declarations in the selector of
    /// the style rule, and the rules nested in it.
    fn lower_at_rule(
        &mut self,
        loc: usize,
        rules: Vec<Rule>,
        context: &Context,
    ) -> (Vec<Rule>, bool) {
        let mut lowered = Vec::new();
        let mut child = Context {
            with_pseudo: context.with_pseudo,
            no_pseudo: context.no_pseudo,
            lowered: &mut lowered,
            had_style_rules: false,
        };
        let remaining = self.lower_children(rules, &mut child);
        let had_style_rules = child.had_style_rules;
        if !remaining.is_empty() {
            let data = R::Selector {
                selectors: context.with_pseudo.to_vec(),
                rules: remaining,
                close: 0,
            };
            lowered.insert(0, Rule::new(loc, data));
        }
        (lowered, had_style_rules)
    }

    /// The selectors of a nested rule with the ones of its parent.
    fn nested_selectors(
        &mut self,
        loc: usize,
        selectors: Vec<ComplexSelector>,
        parents: &[ComplexSelector],
    ) -> Option<Vec<ComplexSelector>> {
        let old_length = selectors.len();
        let old_terms = term_count(&selectors);
        let mut canonical: Vec<ComplexSelector> = selectors
            .into_iter()
            .map(|mut sel| {
                if sel.is_relative() {
                    let ampersand = CompoundSelector {
                        nesting_locs: vec![loc],
                        ..CompoundSelector::default()
                    };
                    sel.0.insert(0, ampersand);
                }
                sel
            })
            .collect();
        let mut out = Vec::new();
        if !self.lowers(feature::IS_PSEUDO_CLASS) || parents.len() <= 1 {
            // `&` is the parent, or `:is(...)` for several ones.
            let single = |loc| match parents {
                [parent] => parent.clone(),
                _ => {
                    let last = parents.last().map(|p| &p.0[0]);
                    ComplexSelector(vec![CompoundSelector {
                        combinator: last.and_then(|c| c.combinator),
                        combinator_loc: last.map_or(0, |c| c.combinator_loc),
                        subclasses: vec![is_pseudo_class(parents.to_vec(), loc)],
                        ..CompoundSelector::default()
                    }])
                }
            };
            for complex in &mut canonical {
                out.push(self.substitute(complex, &mut |loc| single(loc)));
            }
        } else {
            // Every combination of the parents: a dimension for each `&`.
            let mut indices: Vec<usize> = Vec::new();
            loop {
                for complex in &mut canonical {
                    let mut offset = 0;
                    let lowered = self.substitute(complex, &mut |_| {
                        if offset == indices.len() {
                            indices.push(0);
                        }
                        offset += 1;
                        parents[indices[offset - 1]].clone()
                    });
                    out.push(lowered);
                }
                let mut has_next = false;
                for index in indices.iter_mut().rev() {
                    if *index + 1 < parents.len() {
                        *index += 1;
                        has_next = true;
                        break;
                    }
                    *index = 0;
                }
                if !has_next {
                    break;
                }
            }
        }
        let terms = term_count(&out);
        for (n, old) in [(out.len(), old_length), (terms, old_terms)] {
            if n > old && n > MAX_TERMS {
                self.expansion_error(loc, n);
                return None;
            }
        }
        Some(out)
    }

    /// `complex` with another selector for each `&`. Those in a list, as in
    /// `:is(&)`, are replaced in `complex` too: esbuild changes the list in place, and
    /// the next combination of the parents finds the `&` of the first one.
    fn substitute(
        &mut self,
        complex: &mut ComplexSelector,
        with: &mut Replacement,
    ) -> ComplexSelector {
        let mut results = Vec::new();
        for compound in &mut complex.0 {
            self.substitute_ampersands(compound, with, &mut results, false);
        }
        ComplexSelector(results)
    }

    fn substitute_ampersands(
        &mut self,
        sel: &mut CompoundSelector,
        with: &mut Replacement,
        results: &mut Vec<CompoundSelector>,
        strip_leading_combinator: bool,
    ) {
        let mut type_selector = sel.type_selector.clone();
        let mut subclasses = Vec::new();
        let mut combinator = sel.combinator;
        let mut combinator_loc = sel.combinator_loc;
        for &loc in &sel.nesting_locs {
            let mut replacement = with(loc);
            let single = if combinator.is_none() && (replacement.0.len() == 1 || results.is_empty())
            {
                let single = replacement.0.pop().unwrap_or_default();
                results.append(&mut replacement.0);
                combinator = single.combinator.filter(|_| !strip_leading_combinator);
                combinator_loc = if strip_leading_combinator {
                    0
                } else {
                    single.combinator_loc
                };
                single
            } else if replacement.0.len() == 1 {
                replacement.0.remove(0)
            } else {
                self.warn_about_is(loc);
                CompoundSelector {
                    subclasses: vec![is_pseudo_class(vec![replacement], loc)],
                    ..CompoundSelector::default()
                }
            };
            let mut prefix = Vec::new();
            if single.type_selector.is_some() {
                if let Some(existing) = &type_selector {
                    self.warn_about_is(loc);
                    let start = existing
                        .prefix
                        .as_ref()
                        .map_or(existing.name.start, |p| p.start);
                    let selector = CompoundSelector {
                        type_selector: type_selector.clone(),
                        ..CompoundSelector::default()
                    };
                    let list = vec![ComplexSelector(vec![selector])];
                    prefix.push(is_pseudo_class(list, start));
                }
                type_selector = single.type_selector;
            }
            prefix.extend(single.subclasses);
            subclasses.splice(0..0, prefix);
        }
        // `div { :is(&.foo) {} }`.
        for ss in &mut sel.subclasses {
            let SS::PseudoList { selectors, .. } = &mut ss.data else {
                continue;
            };
            for complex in selectors {
                let mut inner = Vec::new();
                for compound in &mut complex.0 {
                    self.substitute_ampersands(compound, with, &mut inner, true);
                }
                complex.0 = inner;
            }
        }
        subclasses.extend_from_slice(&sel.subclasses);
        results.push(CompoundSelector {
            type_selector,
            subclasses,
            nesting_locs: Vec::new(),
            combinator,
            combinator_loc,
        });
    }

    fn warn_about_is(&mut self, loc: usize) {
        if !self.lowers(feature::IS_PSEUDO_CLASS) || !self.nesting_warnings.insert(loc) {
            return;
        }
        let targets = self.targets.map_or(String::new(), |t| format!(" ({t})"));
        let text = format!(
            "Transforming this CSS nesting syntax is not supported in the configured target \
             environment{targets}: it must generate an \":is(...)\", a pseudo-class that some of these \
             browsers do not support"
        );
        self.log.warning(loc, text);
    }
}
