//! Deciding which orphan-rule registration a caret is about.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_facts::{CanDescribeKeyByOwnName, CanNameItem, CanReadByteRange, HasSpanType};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{
    CanCompareMacroCalls, CanListOrphanCandidates, CanReadOrphanTrigger, CanRecognizeCgpMacroSpan,
    HasOrphanCandidateType, OrphanCandidate, OrphanConflict,
};

/// The orphan-rule namespace registration that an `E0210` or an `E0117` at `caret` is about, or
/// `None` when it is about none, which leaves the diagnostic to the ordinary fallback.
///
/// Postcondition: a registration is given only when its impl overlaps or touches `caret`, or when
/// it is the only one of the crate and a CGP macro generated `caret`, and only when its key has a
/// wording and is no blanket key. Of several at `caret`, one that comes from the macro call of
/// `caret` comes first, and then the first in the order of [`CanListOrphanCandidates`]. So where
/// one call writes two, the first is given for the errors of both.
#[cgp_fn]
#[uses(
    CanListOrphanCandidates,
    CanCompareMacroCalls,
    CanReadByteRange,
    CanRecognizeCgpMacroSpan,
    CanDescribeKeyByOwnName,
    CanNameItem,
    CanReadOrphanTrigger
)]
#[use_type(HasSpanType.Span, HasOrphanCandidateType.{open OrphanCandidate})]
pub fn classify_orphan_conflict(&self, caret: Span) -> Option<OrphanConflict> {
    let candidates = self.orphan_candidates();
    let caret_range = Self::byte_range(caret);

    // The offending impl is the one the caret sits on, matched by source range (the macro re-spans
    // its generated impl onto the invocation, whose range the coherence caret shares). The caret of
    // a `#[default_impl]` is the `#[cgp_impl]` attribute. The impl for a path stands there too, but
    // the one for a type or a component's key stands on that key, so the caret lands on none. A
    // lone candidate is still unambiguous then, so fall back to it; more than one leaves the choice
    // ambiguous and declines. The fallback needs a caret a CGP macro generated: an `E0117` names no
    // machinery parameter, so a plain Rust orphan beside a registration reaches this scan too, its
    // caret on an impl the program or its own macro wrote.
    let orphan: &OrphanCandidate = candidates
        .iter()
        .filter(|candidate| candidate.range.overlaps_or_adjacent(caret_range))
        .min_by_key(|candidate| !self.is_of_same_call(candidate.impl_did, caret))
        .or(match candidates.as_slice() {
            [only] if self.is_from_cgp_macro(caret) => Some(only),
            _ => None,
        })?;

    let key = self.describe_key_by_own_name(orphan.key, orphan.impl_did)?;
    // A blanket key is a namespace *join*, not a registration, so decline it rather than word a
    // nonsensical fix.
    if matches!(key, WiringKey::Blanket(_)) {
        return None;
    }

    Some(OrphanConflict {
        namespace: self.item_name(orphan.trait_did),
        key,
        trigger: self.orphan_trigger(orphan.impl_did),
    })
}
