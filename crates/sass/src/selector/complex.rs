use std::{
    collections::HashSet,
    fmt::{self, Display, Write},
    hash::{Hash, Hasher},
    sync::atomic::{AtomicU32, Ordering as AtomicOrdering},
};

use codemap::Span;

use crate::error::SassResult;

use super::{CompoundSelector, Pseudo, SelectorList, SimpleSelector, Specificity};

pub(crate) static COMPLEX_SELECTOR_UNIQUE_ID: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Debug)]
pub(crate) struct ComplexSelectorHashSet(HashSet<u32>);

impl ComplexSelectorHashSet {
    pub fn new() -> Self {
        Self(HashSet::new())
    }

    pub fn insert(&mut self, complex: &ComplexSelector) -> bool {
        self.0.insert(complex.unique_id)
    }

    pub fn contains(&self, complex: &ComplexSelector) -> bool {
        self.0.contains(&complex.unique_id)
    }

    pub fn extend<'a>(&mut self, complexes: impl Iterator<Item = &'a ComplexSelector>) {
        self.0.extend(complexes.map(|complex| complex.unique_id));
    }
}

/// A compound selector and the combinators after it: a
/// `ComplexSelectorComponent` of dart-sass.
struct Step<'a> {
    compound: &'a CompoundSelector,
    combinators: Vec<Combinator>,
    /// Where it is in the components of the selector.
    range: (usize, usize),
}

/// Whether `parents` can be between one complex superselector and another, when
/// the earlier one has the combinator `previous` (`_compatibleWithPreviousCombinator`).
fn compatible_with_previous_combinator(previous: Option<Combinator>, parents: &[Step<'_>]) -> bool {
    if parents.is_empty() || previous.is_none() {
        return true;
    }
    // The child and next sibling combinators require that the *immediate*
    // following component be a superselector. The following sibling one allows
    // intermediate components, but only if they're all siblings.
    previous == Some(Combinator::FollowingSibling)
        && parents.iter().all(|c| {
            matches!(
                c.combinators.first(),
                Some(Combinator::FollowingSibling | Combinator::NextSibling)
            )
        })
}

/// Whether `X combinator1 Y` is a superselector of `X combinator2 Y`.
fn is_supercombinator(combinator1: Option<Combinator>, combinator2: Option<Combinator>) -> bool {
    combinator1 == combinator2
        || (combinator1.is_none() && combinator2 == Some(Combinator::Child))
        || (combinator1 == Some(Combinator::FollowingSibling)
            && combinator2 == Some(Combinator::NextSibling))
}

/// A complex selector.
///
/// A complex selector is composed of `CompoundSelector`s separated by
/// `Combinator`s. It selects elements based on their parent selectors.
#[derive(Clone, Debug)]
pub(crate) struct ComplexSelector {
    /// The components of this selector.
    ///
    /// This is never empty.
    ///
    /// Descendant combinators aren't explicitly represented here. If two
    /// `CompoundSelector`s are adjacent to one another, there's an implicit
    /// descendant combinator between them.
    ///
    /// It's possible for multiple `Combinator`s to be adjacent to one another.
    /// This isn't valid CSS, but Sass supports it for CSS hack purposes.
    pub components: Vec<ComplexSelectorComponent>,

    /// Whether a line break should be emitted *before* this selector.
    pub line_break: bool,

    /// A unique identifier for this complex selector. Used to perform a pointer
    /// equality check, like would be done for objects in a language like JavaScript
    /// or dart
    unique_id: u32,
}

impl PartialEq for ComplexSelector {
    fn eq(&self, other: &Self) -> bool {
        self.components == other.components
    }
}

impl Eq for ComplexSelector {}

impl Hash for ComplexSelector {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.components.hash(state);
    }
}

impl fmt::Display for ComplexSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut last_component = None;

        for component in &self.components {
            if let Some(c) = last_component {
                if !omit_spaces_around(c) && !omit_spaces_around(component) {
                    f.write_char(' ')?;
                }
            }
            write!(f, "{}", component)?;
            last_component = Some(component);
        }
        Ok(())
    }
}

/// When `style` is `OutputStyle::compressed`, omit spaces around combinators.
fn omit_spaces_around(component: &ComplexSelectorComponent) -> bool {
    // todo: compressed
    let is_compressed = false;
    is_compressed && matches!(component, ComplexSelectorComponent::Combinator(..))
}

impl ComplexSelector {
    pub fn new(components: Vec<ComplexSelectorComponent>, line_break: bool) -> Self {
        Self {
            components,
            line_break,
            unique_id: COMPLEX_SELECTOR_UNIQUE_ID.fetch_add(1, AtomicOrdering::Relaxed),
        }
    }

    pub fn max_specificity(&self) -> i32 {
        self.specificity().min
    }

    pub fn min_specificity(&self) -> i32 {
        self.specificity().max
    }

    pub fn specificity(&self) -> Specificity {
        let mut min = 0;
        let mut max = 0;
        for component in &self.components {
            if let ComplexSelectorComponent::Compound(compound) = component {
                min += compound.min_specificity();
                max += compound.max_specificity();
            }
        }
        Specificity::new(min, max)
    }

    pub fn is_invisible(&self) -> bool {
        self.components
            .iter()
            .any(ComplexSelectorComponent::is_invisible)
    }

    /// Returns whether `self` is a superselector of `other`.
    ///
    /// That is, whether `self` matches every element that `other` matches, as well
    /// as possibly additional elements (`complexIsSuperselector`).
    pub fn is_super_selector(&self, other: &Self) -> bool {
        // Selectors with leading or trailing combinators are neither
        // superselectors nor subselectors.
        let is_combinator = |c: Option<&ComplexSelectorComponent>| {
            !matches!(c, Some(ComplexSelectorComponent::Compound(..)))
        };
        if is_combinator(self.components.first())
            || is_combinator(other.components.first())
            || is_combinator(self.components.last())
            || is_combinator(other.components.last())
        {
            return false;
        }

        let complex1 = self.steps();
        let complex2 = other.steps();
        let mut i1 = 0;
        let mut i2 = 0;
        let mut previous_combinator = None;
        loop {
            let remaining1 = complex1.len() - i1;
            let remaining2 = complex2.len() - i2;
            // More complex selectors are never superselectors of less complex ones.
            if remaining1 == 0 || remaining2 == 0 || remaining1 > remaining2 {
                return false;
            }

            let component1 = &complex1[i1];
            if component1.combinators.len() > 1 {
                return false;
            }
            let parents = |end: usize| Some(other.components_of(&complex2[i2..end]));
            if remaining1 == 1 {
                return !complex2.iter().any(|c| c.combinators.len() > 1)
                    && component1.compound.is_super_selector(
                        complex2[complex2.len() - 1].compound,
                        &parents(complex2.len() - 1),
                    );
            }

            // Find the first index `end_of_subselector` in `complex2` such that
            // `complex2[i2..=end_of_subselector]` is a subselector of `component1`.
            let mut end_of_subselector = i2;
            loop {
                let component2 = &complex2[end_of_subselector];
                if component2.combinators.len() > 1 {
                    return false;
                }
                if component1
                    .compound
                    .is_super_selector(component2.compound, &parents(end_of_subselector))
                {
                    break;
                }
                end_of_subselector += 1;
                if end_of_subselector == complex2.len() - 1 {
                    // Stop before the superselector would encompass all of
                    // `complex2`, which would leave nothing for the rest of
                    // `complex1`.
                    return false;
                }
            }

            if !compatible_with_previous_combinator(
                previous_combinator,
                &complex2[i2..end_of_subselector],
            ) {
                return false;
            }

            let combinator1 = component1.combinators.first().copied();
            let combinator2 = complex2[end_of_subselector].combinators.first().copied();
            if !is_supercombinator(combinator1, combinator2) {
                return false;
            }

            i1 += 1;
            i2 = end_of_subselector + 1;
            previous_combinator = combinator1;

            if complex1.len() - i1 == 1 {
                if combinator1 == Some(Combinator::FollowingSibling) {
                    // The selector `.foo ~ .bar` is only a superselector of
                    // selectors that *exclusively* contain subcombinators of `~`.
                    let mut between = complex2[..complex2.len() - 1].iter().skip(i2);
                    if !between
                        .all(|c| is_supercombinator(combinator1, c.combinators.first().copied()))
                    {
                        return false;
                    }
                } else if combinator1.is_some() && complex2.len() - i2 > 1 {
                    // `.foo > .bar` and `.foo + bar` aren't superselectors of any
                    // selectors with more than one combinator.
                    return false;
                }
            }
        }
    }

    /// The compound selectors, each with the combinators after it. This
    /// selector must start with a compound one.
    fn steps(&self) -> Vec<Step<'_>> {
        let mut steps: Vec<Step<'_>> = Vec::new();
        for (index, component) in self.components.iter().enumerate() {
            match component {
                ComplexSelectorComponent::Compound(compound) => steps.push(Step {
                    compound,
                    combinators: Vec::new(),
                    range: (index, index + 1),
                }),
                ComplexSelectorComponent::Combinator(combinator) => {
                    if let Some(step) = steps.last_mut() {
                        step.combinators.push(*combinator);
                        step.range.1 = index + 1;
                    }
                }
            }
        }
        steps
    }

    fn components_of(&self, steps: &[Step<'_>]) -> Vec<ComplexSelectorComponent> {
        match (steps.first(), steps.last()) {
            (Some(first), Some(last)) => self.components[first.range.0..last.range.1].to_vec(),
            _ => Vec::new(),
        }
    }

    pub fn contains_parent_selector(&self) -> bool {
        self.components.iter().any(|c| {
            if let ComplexSelectorComponent::Compound(compound) = c {
                compound.components.iter().any(|simple| {
                    if simple.is_parent() {
                        return true;
                    }
                    if let SimpleSelector::Pseudo(Pseudo {
                        selector: Some(sel),
                        ..
                    }) = simple
                    {
                        return sel.contains_parent_selector();
                    }
                    false
                })
            } else {
                false
            }
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Copy, Hash)]
pub(crate) enum Combinator {
    /// Matches the right-hand selector if it's immediately adjacent to the
    /// left-hand selector in the DOM tree.
    ///
    /// `'+'`
    NextSibling,

    /// Matches the right-hand selector if it's a direct child of the left-hand
    /// selector in the DOM tree.
    ///
    /// `'>'`
    Child,

    /// Matches the right-hand selector if it comes after the left-hand selector
    /// in the DOM tree.
    ///
    /// `'~'`
    FollowingSibling,
}

impl Display for Combinator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char(match self {
            Self::NextSibling => '+',
            Self::Child => '>',
            Self::FollowingSibling => '~',
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub(crate) enum ComplexSelectorComponent {
    Combinator(Combinator),
    Compound(CompoundSelector),
}

impl ComplexSelectorComponent {
    pub fn is_invisible(&self) -> bool {
        match self {
            Self::Combinator(..) => false,
            Self::Compound(c) => c.is_invisible(),
        }
    }

    pub fn is_compound(&self) -> bool {
        matches!(self, Self::Compound(..))
    }

    pub fn is_combinator(&self) -> bool {
        matches!(self, Self::Combinator(..))
    }

    pub fn resolve_parent_selectors(
        self,
        span: Span,
        parent: SelectorList,
    ) -> SassResult<Option<Vec<ComplexSelector>>> {
        match self {
            Self::Compound(c) => c.resolve_parent_selectors(span, parent),
            Self::Combinator(..) => todo!(),
        }
    }

    pub fn as_compound(&self) -> &CompoundSelector {
        match self {
            Self::Compound(c) => c,
            Self::Combinator(..) => unreachable!(),
        }
    }
}

impl Display for ComplexSelectorComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compound(c) => write!(f, "{}", c),
            Self::Combinator(c) => write!(f, "{}", c),
        }
    }
}
