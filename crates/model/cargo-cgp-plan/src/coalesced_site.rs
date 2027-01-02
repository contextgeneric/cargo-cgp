//! The label of the further sites of a coalesced block.

/// The label on each failing site of a coalesced block after the first, which is the block's caret.
/// An editor publishes one diagnostic per primary span, so the other sites ride as labelled
/// secondary spans and the block stays one diagnostic.
pub const COALESCED_SITE_LABEL: &str = "also required here";
