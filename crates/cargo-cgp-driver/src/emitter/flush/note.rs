//! Rendering a resolution's deferred `root cause:` note into its diagnostic.

use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_error_processing::{PendingNote, RenderNote};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_postprocess::{HasMessageCx, PostprocessText};
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;
use rustc_errors::{DiagInner, Sublevel};

use crate::emitter::edit::subdiag;
use crate::emitter::flush::ChainNodeSet;

/// Render a deferred [`PendingNote`] against the `seen` set shared by this flush and add it to
/// `diag`, ahead of its `help`s, so each fix follows the cause it repairs. The note is
/// post-processed on its own, since the rest of the diagnostic was already processed when it
/// arrived and re-running the passes over it could compound.
#[cgp_fn]
#[uses(RenderNote)]
#[use_type(HasLeafType.{Leaf = Leaf}, HasChainTypes.{open ChainNode})]
pub fn insert_note(&self, diag: &mut DiagInner, note: &PendingNote, seen: &mut ChainNodeSet)
where
    Self: for<'a> HasMessageCx<'a, MessageCx: PostprocessText>,
{
    // A resolver-built note never carries the `` `HasField<…>` is not implemented `` clause the
    // missing-field reword keys on (see
    // cgp-knowledge-base/cargo-cgp/implementation/post-processing.md), so that branch has nothing
    // to match and the flag it needs is moot here.
    const HAS_FIELD_IMPLS: bool = false;
    let cx = self.message_cx(Origin::Rewritten, HAS_FIELD_IMPLS);
    let notes: Vec<_> = self
        .render_note(note, seen)
        .into_iter()
        .map(|text| {
            let text = cx.postprocess_text(&text).unwrap_or(text);
            subdiag(Sublevel::Note, text)
        })
        .collect();
    let first_help = diag
        .children
        .iter()
        .position(|child| child.level == Sublevel::Help)
        .unwrap_or(diag.children.len());
    diag.children.splice(first_help..first_help, notes);
}
