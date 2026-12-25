//! The component of one pass over a message's text.

use cgp::prelude::*;

/// Recovering one CGP construct in a message's text.
#[cgp_component(TextPass)]
pub trait CanRecoverText {
    /// The text with the construct written as a program writes it, or `None` when the pass changes
    /// nothing.
    fn recover_text(&self, text: &str) -> Option<String>;
}
