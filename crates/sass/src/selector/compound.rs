use std::fmt::{self, Write};

use codemap::Span;

use crate::error::SassResult;

use super::{
    ComplexSelector, ComplexSelectorComponent, Namespace, Pseudo, SelectorList, SimpleSelector,
    Specificity,
};

/// A compound selector is composed of several
/// simple selectors
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub(crate) struct CompoundSelector {
    pub components: Vec<SimpleSelector>,
}

impl fmt::Display for CompoundSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut did_write = false;
        for simple in &self.components {
            if did_write {
                write!(f, "{}", simple)?;
            } else {
                let s = simple.to_string();
                if !s.is_empty() {
                    did_write = true;
                }
                write!(f, "{}", s)?;
            }
        }

        // If we emit an empty compound, it's because all of the components got
        // optimized out because they match all selectors, so we just emit the
        // universal selector.
        if !did_write {
            f.write_char('*')?;
        }

        Ok(())
    }
}

impl CompoundSelector {
    pub fn max_specificity(&self) -> i32 {
        self.specificity().max
    }

    pub fn min_specificity(&self) -> i32 {
        self.specificity().min
    }

    /// Returns tuple of (min, max) specificity
    pub fn specificity(&self) -> Specificity {
        let mut min = 0;
        let mut max = 0;
        for simple in &self.components {
            min += simple.min_specificity();
            max += simple.max_specificity();
        }
        Specificity::new(min, max)
    }

    pub fn is_invisible(&self) -> bool {
        self.components.iter().any(SimpleSelector::is_invisible)
    }

    pub fn is_super_selector(
        &self,
        other: &Self,
        parents: &Option<Vec<ComplexSelectorComponent>>,
    ) -> bool {
        let is_complicated = |c: &Self| {
            c.components.iter().any(|simple| {
                matches!(simple, SimpleSelector::Pseudo(p) if !p.is_class || p.selector.is_some())
            })
        };
        if !is_complicated(self) && !is_complicated(other) {
            return self.components.len() <= other.components.len()
                && self
                    .components
                    .iter()
                    .all(|simple1| simple1.is_super_selector_of_compound(other));
        }

        // Pseudo elements change the target of a compound selector rather than
        // narrow it. If either selector has one, both must have the *same* one,
        // and the order of the selectors around it matters.
        let pseudo_element = |c: &Self| {
            c.components.iter().position(|simple| {
                matches!(
                    simple,
                    SimpleSelector::Pseudo(Pseudo {
                        is_class: false,
                        ..
                    })
                )
            })
        };
        match (pseudo_element(self), pseudo_element(other)) {
            (Some(index1), Some(index2)) => {
                let one = |c: &Self, index: usize| Self {
                    components: vec![c.components[index].clone()],
                };
                return one(self, index1).matches_every_simple(&one(other, index2), &None)
                    && Self::is_super_list(
                        &self.components[..index1],
                        &other.components[..index2],
                        parents,
                    )
                    && Self::is_super_list(
                        &self.components[index1 + 1..],
                        &other.components[index2 + 1..],
                        parents,
                    );
            }
            (None, None) => {}
            _ => return false,
        }

        self.matches_every_simple(other, parents)
    }

    /// Whether every simple selector of this one has a match in `other`.
    fn matches_every_simple(
        &self,
        other: &Self,
        parents: &Option<Vec<ComplexSelectorComponent>>,
    ) -> bool {
        self.components.iter().all(|simple1| match simple1 {
            SimpleSelector::Pseudo(
                pseudo @ Pseudo {
                    selector: Some(..), ..
                },
            ) => pseudo.is_super_selector(other, parents.clone()),
            _ => simple1.is_super_selector_of_compound(other),
        })
    }

    /// `_compoundComponentsIsSuperselector`.
    fn is_super_list(
        simples1: &[SimpleSelector],
        simples2: &[SimpleSelector],
        parents: &Option<Vec<ComplexSelectorComponent>>,
    ) -> bool {
        if simples1.is_empty() {
            return true;
        }
        let compound = |simples: &[SimpleSelector]| Self {
            components: simples.to_vec(),
        };
        let other = if simples2.is_empty() {
            compound(&[SimpleSelector::Universal(Namespace::Asterisk)])
        } else {
            compound(simples2)
        };
        compound(simples1).is_super_selector(&other, parents)
    }

    /// Returns a new `CompoundSelector` based on `compound` with all
    /// `SimpleSelector::Parent`s replaced with `parent`.
    ///
    /// Returns `None` if `compound` doesn't contain any `SimpleSelector::Parent`s.
    pub fn resolve_parent_selectors(
        self,
        span: Span,
        parent: SelectorList,
    ) -> SassResult<Option<Vec<ComplexSelector>>> {
        let contains_selector_pseudo = self.components.iter().any(|simple| {
            if let SimpleSelector::Pseudo(Pseudo {
                selector: Some(sel),
                ..
            }) = simple
            {
                sel.contains_parent_selector()
            } else {
                false
            }
        });

        if !contains_selector_pseudo && !self.components[0].is_parent() {
            return Ok(None);
        }

        let resolved_members: Vec<SimpleSelector> = if contains_selector_pseudo {
            self.components
                .clone()
                .into_iter()
                .map(|simple| {
                    if let SimpleSelector::Pseudo(mut pseudo) = simple {
                        if let Some(sel) = pseudo.selector.clone() {
                            if !sel.contains_parent_selector() {
                                return Ok(SimpleSelector::Pseudo(pseudo));
                            }

                            pseudo.selector = Some(Box::new(
                                sel.resolve_parent_selectors(Some(parent.clone()), false)?,
                            ));
                        }

                        Ok(SimpleSelector::Pseudo(pseudo))
                    } else {
                        Ok(simple)
                    }
                })
                .collect::<SassResult<Vec<SimpleSelector>>>()?
        } else {
            self.components.clone()
        };

        if let Some(SimpleSelector::Parent(suffix)) = self.components.first() {
            if self.components.len() == 1 && suffix.is_none() {
                return Ok(Some(parent.components));
            }
        } else {
            return Ok(Some(vec![ComplexSelector::new(
                vec![ComplexSelectorComponent::Compound(CompoundSelector {
                    components: resolved_members,
                })],
                false,
            )]));
        }

        let parent_span = parent.span;

        Ok(Some(
            parent
                .components
                .into_iter()
                .map(move |mut complex| {
                    let last_component = complex.components.last();
                    let last = if let Some(ComplexSelectorComponent::Compound(c)) = last_component {
                        c.clone()
                    } else {
                        return Err((
                            format!("Parent \"{}\" is incompatible with this selector.", complex),
                            span,
                        )
                            .into());
                    };

                    let mut components = last.components;

                    if let Some(SimpleSelector::Parent(Some(suffix))) = self.components.first() {
                        let mut end = components.pop().unwrap();
                        end.add_suffix(suffix, parent_span)?;
                        components.push(end);
                    }

                    components.extend(resolved_members.clone().into_iter().skip(1));

                    let last = CompoundSelector { components };

                    complex.components.pop();

                    let mut components = complex.components;
                    components.push(ComplexSelectorComponent::Compound(last));

                    Ok(ComplexSelector::new(components, complex.line_break))
                })
                .collect::<SassResult<Vec<ComplexSelector>>>()?,
        ))
    }

    /// Returns a `CompoundSelector` that matches only elements that are matched by
    /// both `compound1` and `compound2`.
    ///
    /// If no such selector can be produced, returns `None`.
    ///
    /// `unifyCompound` of dart-sass 1.102 (1.79.5+): the simple selectors of
    /// `other` go into `self`, and the pseudo-classes after a pseudo-element
    /// are unified separately, to keep their order relative to it. In the
    /// 1.66 mode, the old algorithm: the simple selectors of `self` go into
    /// `other`.
    pub fn unify(self, other: Self) -> Option<Self> {
        if crate::options::current_version() == crate::DartSassVersion::V1_66_0 {
            let mut components = other.components;
            for simple in self.components {
                components = simple.unify(std::mem::take(&mut components))?;
            }
            return Some(Self { components });
        }
        let mut result = self.components;
        let mut pseudo_result: Vec<SimpleSelector> = Vec::new();
        let mut pseudo_element_found = false;
        for simple in other.components {
            let is_pseudo = matches!(simple, SimpleSelector::Pseudo(..));
            if pseudo_element_found && is_pseudo {
                pseudo_result = simple.unify(std::mem::take(&mut pseudo_result))?;
            } else {
                pseudo_element_found |= matches!(&simple, SimpleSelector::Pseudo(p) if !p.is_class);
                result = simple.unify(std::mem::take(&mut result))?;
            }
        }
        result.extend(pseudo_result);
        Some(Self { components: result })
    }

    /// Adds a `SimpleSelector::Parent` to the beginning of `compound`, or returns `None` if
    /// that wouldn't produce a valid selector.
    pub fn prepend_parent(mut self) -> Option<Self> {
        Some(match self.components.first()? {
            SimpleSelector::Universal(..) => return None,
            SimpleSelector::Type(name) => {
                if name.namespace != Namespace::None {
                    return None;
                }
                let mut components = vec![SimpleSelector::Parent(Some(name.ident.clone()))];
                components.extend(self.components.into_iter().skip(1));

                Self { components }
            }
            _ => {
                let mut components = vec![SimpleSelector::Parent(None)];
                components.append(&mut self.components);
                Self { components }
            }
        })
    }
}
