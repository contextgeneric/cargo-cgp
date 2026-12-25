//! The question of what the program has at a place.

use cgp::prelude::*;

use crate::HasSpanType;

/// Reading the text of the program.
#[cgp_component(SourceTextReader)]
#[use_type(HasSpanType.Span)]
pub trait CanReadSourceText {
    /// The text that the program has at `span`, or `None` when the source is not at hand.
    fn source_text(&self, span: Span) -> Option<String>;
}
