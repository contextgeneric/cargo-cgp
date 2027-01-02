//! The `root cause:` note a plan leaves for the flush to render.

use std::collections::HashSet;

use cargo_cgp_cause::{Cause, ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_leaf::{Leaf, RealLeaf};
use cargo_cgp_wiring_overflow::growing_lookup_note;
use cgp::prelude::*;

use crate::note::CauseNotes;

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
    /// The first larger requirement of a lookup that grows beside the causes, if any.
    pub growing: Option<String>,
}

/// Render `note` against `seen`, the subtrees the compilation's earlier notes already drew. A
/// caller with no such context (a unit test, or any single-diagnostic use) passes a fresh set.
///
/// Postcondition: no note without a cause. With one, the note on the causes comes first, and is the
/// same whether a lookup grows or not. The note on that lookup follows it exactly when one does.
#[cgp_fn]
#[uses(CauseNotes)]
#[use_type(HasLeafType.{Leaf = Leaf}, HasChainTypes.{open ChainNode})]
pub fn render_note(&self, note: &PendingNote, seen: &mut HashSet<ChainNode>) -> Vec<String> {
    let mut notes = self.cause_notes(&note.causes, note.header_leaf.as_ref(), seen);
    if !notes.is_empty() {
        notes.extend(note.growing.as_deref().map(growing_lookup_note));
    }
    notes
}
