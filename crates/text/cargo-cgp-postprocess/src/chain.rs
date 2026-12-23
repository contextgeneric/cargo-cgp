//! The post-processing of a message, over the context that lists its passes.

use cargo_cgp_strip_paths::strip_unambiguous_paths;
use cargo_cgp_text_pass::{CanRecoverText, Origin};
use cgp::prelude::*;

use crate::message_cx::HasAmbiguousNames;

/// Post-process one message, returning the rewritten text when that changed it and `None`
/// otherwise. The paths are stripped first, so the context's passes match the bare names. The
/// passes then recover the CGP constructs. For an [`Origin::Untransformed`] message the strip alone
/// never counts as a change.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/post-processing.md` for the passes and why
/// their order matters.
#[cgp_fn]
#[uses(HasAmbiguousNames, CanRecoverText)]
pub fn postprocess_text(&self, #[implicit] origin: Origin, text: &str) -> Option<String> {
    let stripped = strip_unambiguous_paths(text, self.ambiguous_names());
    let recovered = self.recover_text(stripped.as_deref().unwrap_or(text));
    match origin {
        Origin::Rewritten => recovered.or(stripped),
        Origin::Untransformed => recovered,
    }
}

/// Post-process a message rustc built from several *styled fragments*, reading them as the one text
/// they render as. Returns the rewritten whole when reading them together achieves something
/// reading them singly cannot, and `None` to keep the fragments (and their styling) as they are.
///
/// Precondition: the caller has run [`PostprocessText`] over each fragment.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/post-processing.md`.
#[cgp_fn]
#[uses(PostprocessText)]
pub fn postprocess_fragments(&self, fragments: &[&str]) -> Option<String> {
    if fragments.len() < 2 {
        return None;
    }
    let joined = fragments.concat();
    let rewritten = self.postprocess_text(&joined)?;
    (rewritten != joined).then_some(rewritten)
}
