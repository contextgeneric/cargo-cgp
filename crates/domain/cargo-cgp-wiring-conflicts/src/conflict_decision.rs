//! Deciding which wiring conflict two carets are about.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanDescribeKey, CanListLocalImpls, CanListWiringEntries, CanPrintTy, CanReadByteRange,
    CanRecognizeNamespace, HasLocalImplType, HasSpanType, HasWiringEntryType, LocalImpl,
    WiringEntry,
};
use cargo_cgp_item_names::{DELEGATE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_signals::{conflicting_trait_in_text, own_name_of_trait};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{
    CanChooseConflictingPair, CanDescribeNamespace, CanRecognizeImplOverlap,
    CanRecognizeProviderMarker, CanRelateDirectEntries, CanRelateRedirects, ConflictSide,
    HasConflictSideType, MultipleNamespaces, WiringConflict,
};

/// The trait whose impls an `E0119` says conflict.
///
/// An entry gives an impl of `DelegateComponent` and one of `IsProviderFor`, and both errors on a
/// key that is wired twice have the same carets. So the message alone tells the two apart. The
/// decision still looks for the impls at the carets, since a program can name its own trait so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictTrait {
    /// The message is about `DelegateComponent`.
    Delegate,
    /// The message is about `IsProviderFor`.
    IsProviderFor,
    /// The message is about neither, such as one on a namespace, which is a trait of its own.
    Other,
}

/// The trait that `message`, the main message of an `E0119`, is about.
///
/// Postcondition: only the trait's own name counts. A type of the message can have a name that
/// starts like one of the two, such as a context `IsProviderForApp`.
pub fn conflict_trait_of(message: &str) -> ConflictTrait {
    match conflicting_trait_in_text(message).and_then(own_name_of_trait) {
        Some(IS_PROVIDER_FOR_TRAIT) => ConflictTrait::IsProviderFor,
        Some(DELEGATE_COMPONENT_TRAIT) => ConflictTrait::Delegate,
        _ => ConflictTrait::Other,
    }
}

/// What to make of an `E0119` on `conflict_trait` at `caret`, where `labels` are the labelled spans
/// of the diagnostic, the caret among them or not, and `conflicting` is the type that its message
/// says both impls are for, when it names one. `None` leaves the diagnostic to the ordinary
/// fallback.
///
/// Postcondition: a conflict of `IsProviderFor` impls is dropped or left. Any other is reworded or
/// left.
#[cgp_fn]
#[uses(
    CanReadByteRange,
    CanConfirmTwinConflict,
    CanClassifyTableConflict,
    CanClassifyNamespaceConflict
)]
#[use_type(HasSpanType.Span)]
pub fn classify_wiring_conflict(
    &self,
    conflict_trait: ConflictTrait,
    caret: Span,
    labels: &[Span],
    conflicting: Option<&str>,
) -> Option<Claim<WiringConflict>> {
    let caret_range = Self::byte_range(caret);
    let others: Vec<ByteRange> = labels
        .iter()
        .map(|&label| Self::byte_range(label))
        .filter(|&label| label != caret_range)
        .collect();
    match conflict_trait {
        ConflictTrait::IsProviderFor => self
            .has_twin_conflict(caret_range, &others)
            .then_some(Claim::Drop),
        ConflictTrait::Delegate => self
            .classify_table_conflict(caret, &others, conflicting)
            .map(Claim::Take),
        ConflictTrait::Other => self
            .classify_namespace_conflict(caret, &others, conflicting)
            .map(Claim::Take),
    }
}

/// Whether the compiler reports the conflict of the `IsProviderFor` impls at `caret` and at one of
/// `others`, or of two at `caret` when there are no `others`, on another trait too. Dropping this
/// error then leaves one.
///
/// A macro writes an `IsProviderFor` impl beside each entry and each provider's impl, all at one
/// place. Two such impls conflict when the impls beside them do.
///
/// Postcondition: `true` only when an impl of CGP's `IsProviderFor` is at `caret`, and when two
/// impls of one other trait that overlap stand at these places. An entry that collides with a
/// provider's impl shares no other trait with it, so its error stays.
#[cgp_fn(CanConfirmTwinConflict)]
#[uses(CanListLocalImpls, CanRecognizeProviderMarker, CanRecognizeImplOverlap)]
#[use_type(HasLocalImplType.{open LocalImpl})]
pub fn has_twin_conflict(&self, caret: ByteRange, others: &[ByteRange]) -> bool {
    let (markers, twins): (Vec<LocalImpl>, Vec<LocalImpl>) = self
        .local_impls_at(caret)
        .into_iter()
        .partition(|found| self.is_provider_marker(found.trait_did));
    if markers.is_empty() || twins.is_empty() {
        return false;
    }
    let conflicts = |one: &LocalImpl, other: &LocalImpl| {
        one.trait_did == other.trait_did && self.do_impls_overlap(one.impl_did, other.impl_did)
    };
    if others.is_empty() {
        let mut earlier = twins.iter().enumerate();
        return earlier.any(|(place, one)| {
            let mut later = twins[place + 1..].iter();
            later.any(|other| conflicts(one, other))
        });
    }
    others.iter().any(|&other| {
        self.local_impls_at(other)
            .iter()
            .any(|found| twins.iter().any(|twin| conflicts(found, twin)))
    })
}

/// The conflict of the entry at `caret` with one at one of `others`, both of wiring tables, or
/// `None` when no two such entries are there, or when a key that the conflict would name has no
/// wording.
///
/// The compiler labels the earlier impl only when it is local. It names one of another crate, such
/// as a join there, in a note alone, and the decision then cannot say what the key collides with.
///
/// Postcondition: the two entries are those that
/// [`conflicting_pair`](CanChooseConflictingPair::conflicting_pair) chooses, of the entries at each
/// place in the order of [`local_wiring_entries`](CanListWiringEntries::local_wiring_entries). The
/// conflict is reported on the table of the later one.
#[cgp_fn(CanClassifyTableConflict)]
#[uses(
    CanReadByteRange,
    CanListWiringEntries,
    CanListLocalImpls,
    CanChooseConflictingPair,
    CanDescribeKey,
    CanPrintTy,
    CanRelateRedirects,
    CanRelateDirectEntries
)]
#[use_type(
    HasSpanType.Span,
    HasLocalImplType.{open LocalImpl},
    HasWiringEntryType.{open WiringEntry},
    HasConflictSideType.{open ConflictSide},
)]
pub fn classify_table_conflict(
    &self,
    caret: Span,
    others: &[ByteRange],
    conflicting: Option<&str>,
) -> Option<WiringConflict> {
    let entries = self.local_wiring_entries();
    let entries_at = |range: ByteRange| -> Vec<LocalImpl> {
        let impls = self.local_impls_at(range);
        entries
            .iter()
            .filter_map(|entry| {
                let mut found = impls.iter();
                found.find(|found| found.impl_did == entry.impl_did)
            })
            .copied()
            .collect()
    };
    let at_caret = entries_at(Self::byte_range(caret));
    let elsewhere: Vec<LocalImpl> = others.iter().flat_map(|&other| entries_at(other)).collect();
    let (earlier, later): (LocalImpl, LocalImpl) =
        self.conflicting_pair(caret, &at_caret, &elsewhere, conflicting)?;
    let side = |chosen: &LocalImpl| {
        let mut entries = entries.iter();
        let entry: &WiringEntry = entries.find(|entry| entry.impl_did == chosen.impl_did)?;
        Some(ConflictSide {
            impl_did: entry.impl_did,
            key: entry.key,
        })
    };
    let (first, conflicting) = (side(&earlier)?, side(&later)?);

    let table = self.print_ty(later.self_ty);
    if let Some(conflict) = self.relate_redirects(&table, &first, &conflicting) {
        return Some(conflict);
    }
    let key = self.describe_key(conflicting.key, conflicting.impl_did)?;
    let first_key = self.describe_key(first.key, first.impl_did)?;
    match (first_key, key) {
        // Two entries for every key: a context that joins more than one namespace. A join is
        // written as a loop over every key, so such a loop beside a join reads the same.
        (WiringKey::Blanket(first), WiringKey::Blanket(second)) => {
            Some(WiringConflict::MultipleNamespaces(MultipleNamespaces {
                context: table,
                first,
                second,
            }))
        }
        (first_key, key) => self.relate_direct_entries(table, &first, first_key, &conflicting, key),
    }
}

/// The conflict of the entry at `caret` with one at one of `others`, both of one namespace, or
/// `None` when no two such entries are there, or when a key that the conflict would name, or that
/// of the later entry, has no wording.
///
/// Postcondition: the two entries are those that
/// [`conflicting_pair`](CanChooseConflictingPair::conflicting_pair) chooses. The entries that a
/// macro of the program writes can have one span. The conflict is reported on the namespace of the
/// later one.
#[cgp_fn(CanClassifyNamespaceConflict)]
#[uses(
    CanReadByteRange,
    CanListLocalImpls,
    CanChooseConflictingPair,
    CanRecognizeNamespace,
    CanDescribeNamespace,
    CanDescribeKey,
    CanRelateRedirects,
    CanRelateDirectEntries
)]
#[use_type(
    HasSpanType.Span,
    HasLocalImplType.{open LocalImpl},
    HasConflictSideType.{open ConflictSide},
)]
pub fn classify_namespace_conflict(
    &self,
    caret: Span,
    others: &[ByteRange],
    conflicting: Option<&str>,
) -> Option<WiringConflict> {
    let entries_at = |range: ByteRange| -> Vec<LocalImpl> {
        let impls = self.local_impls_at(range).into_iter();
        impls
            .filter(|found| self.is_namespace(found.trait_did))
            .collect()
    };
    let at_caret = entries_at(Self::byte_range(caret));
    let elsewhere: Vec<LocalImpl> = others.iter().flat_map(|&other| entries_at(other)).collect();
    let (earlier, later): (LocalImpl, LocalImpl) =
        self.conflicting_pair(caret, &at_caret, &elsewhere, conflicting)?;
    let side = |chosen: LocalImpl| ConflictSide {
        impl_did: chosen.impl_did,
        key: chosen.self_ty,
    };
    let (first, conflicting) = (side(earlier), side(later));

    let key = self.describe_key(conflicting.key, conflicting.impl_did)?;
    let namespace = self.describe_namespace(conflicting.impl_did);
    // An entry can also collide with the one by which the namespace inherits its parent, which
    // maps the key to what the parent does.
    if let Some(conflict) = self.relate_redirects(&namespace, &first, &conflicting) {
        return Some(conflict);
    }
    let first_key = self.describe_key(first.key, first.impl_did)?;
    self.relate_direct_entries(namespace, &first, first_key, &conflicting, key)
}
