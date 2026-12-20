use codemap::Span;

use crate::ast::CssMediaQuery;

use super::{ComplexSelector, SimpleSelector};

thread_local! {
    static NEXT_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A number that identifies an extension, as its object does in dart-sass.
pub(super) fn next_id() -> u64 {
    NEXT_ID.with(|id| {
        id.set(id.get() + 1);
        id.get()
    })
}

#[derive(Clone, Debug)]
pub(crate) struct Extension {
    /// The same number in every copy of this extension.
    pub id: u64,

    /// The selector in which the `@extend` appeared.
    pub extender: ComplexSelector,

    /// The selector that's being extended.
    ///
    /// `None` for one-off extensions.
    pub target: Option<SimpleSelector>,

    /// The minimum specificity required for any selector generated from this
    /// extender.
    pub specificity: i32,

    /// Whether this extension is optional.
    pub is_optional: bool,

    /// Whether this is a one-off extender representing a selector that was
    /// originally in the document, rather than one defined with `@extend`.
    pub is_original: bool,

    /// The media query context to which this extend is restricted, or `None` if
    /// it can apply within any context.
    pub media_context: Option<Vec<CssMediaQuery>>,

    /// The span in which `extender` was defined.
    pub span: Span,

    /// The extensions that were merged into this one, if any.
    pub left: Option<Box<Extension>>,
    pub right: Option<Box<Extension>>,
}

impl Extension {
    pub fn one_off(
        extender: ComplexSelector,
        specificity: Option<i32>,
        is_original: bool,
        span: Span,
    ) -> Self {
        Self {
            id: next_id(),
            specificity: specificity.unwrap_or_else(|| extender.max_specificity()),
            extender,
            target: None,
            span,
            is_optional: true,
            is_original,
            media_context: None,
            left: None,
            right: None,
        }
    }

    /// Whether the `media_context` of a selector is compatible with the query
    /// context of this extender.
    pub fn is_compatible_with(&self, media_context: &Option<Vec<CssMediaQuery>>) -> bool {
        self.media_context.is_none() || self.media_context == *media_context
    }

    /// Adds the mandatory extensions that this one merges, or itself, to `out`.
    pub fn mandatory<'a>(&'a self, out: &mut Vec<&'a Extension>) {
        match (&self.left, &self.right) {
            (Some(left), Some(right)) => {
                left.mandatory(out);
                right.mandatory(out);
            }
            _ if !self.is_optional => out.push(self),
            _ => {}
        }
    }

    #[allow(clippy::missing_const_for_fn)]
    pub fn with_extender(mut self, extender: ComplexSelector) -> Self {
        self.id = next_id();
        self.specificity = extender.max_specificity();
        self.extender = extender;
        self.left = None;
        self.right = None;
        self
    }
}
