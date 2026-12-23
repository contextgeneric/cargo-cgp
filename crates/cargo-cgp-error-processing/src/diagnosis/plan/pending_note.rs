//! The `root cause:` note a plan leaves for the flush to render.

use std::collections::HashSet;

use cgp::prelude::*;

use crate::diagnosis::cause::HasLeafType;
use crate::diagnosis::leaf::{Leaf, RealLeaf};
use crate::diagnosis::node::{ChainNode, HasChainTypes};
use crate::diagnosis::resolved::Cause;
use crate::diagnosis::wording::CauseNotes;

/// The `root cause:` note as the inputs it renders from, rather than as text.
///
/// Rendering is deferred because a note elides against what *other* notes of the same compilation
/// already drew (see [`CauseNotes::cause_notes`]), and only the emitter's flush knows the order
/// they will appear in. Keeping the note in this form rather than as a rendered string alongside is
/// deliberate: two representations of one note would let the tests pin one while the emitter shows
/// the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingNote {
    /// The coalesced causes, one per distinct root cause.
    pub causes: Vec<Cause<RealLeaf>>,
    /// The leaf the header states, if any, whose lead is then redundant.
    pub header_leaf: Option<Leaf>,
}

/// Render `note` against `seen`, the subtrees the compilation's earlier notes already drew. A
/// caller with no such context (a unit test, or any single-diagnostic use) passes a fresh set.
/// Yields one note, or none when there are no causes.
#[cgp_fn]
#[uses(CauseNotes)]
#[use_type(HasLeafType.{Leaf = Leaf}, HasChainTypes.{open ChainNode})]
pub fn render_note(&self, note: &PendingNote, seen: &mut HashSet<ChainNode>) -> Vec<String> {
    self.cause_notes(&note.causes, note.header_leaf.as_ref(), seen)
}
