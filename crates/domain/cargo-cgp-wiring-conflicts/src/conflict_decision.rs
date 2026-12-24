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
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{
    CanDescribeNamespace, CanRecognizeProviderMarker, CanRelateDirectEntries, CanRelateRedirects,
    ConflictSide, HasConflictSideType, MultipleNamespaces, WiringConflict,
};

/// The trait whose impls an `E0119` says conflict.
///
/// An entry gives an impl of `DelegateComponent` and one of `IsProviderFor`, and both errors on a
/// key that is wired twice have the same carets. So the message alone tells the two apart. The
/// decision still looks for the impls at the carets, since a program can name its own trait so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictTrait {
    /// The message names `DelegateComponent`.
    Delegate,
    /// The message names `IsProviderFor`.
    IsProviderFor,
    /// The message names neither, such as one on a namespace, which is a trait of its own.
    Other,
}

/// The trait that `message`, the main message of an `E0119`, is about.
///
/// Postcondition: a message that names both traits is about `IsProviderFor`. An error on
/// `DelegateComponent` names the other one only when a type of the program has its name.
pub fn conflict_trait_of(message: &str) -> ConflictTrait {
    if message.contains(IS_PROVIDER_FOR_TRAIT) {
        ConflictTrait::IsProviderFor
    } else if message.contains(DELEGATE_COMPONENT_TRAIT) {
        ConflictTrait::Delegate
    } else {
        ConflictTrait::Other
    }
}

/// What to make of an `E0119` on `conflict_trait` at `caret`, where `labels` are the labelled spans
/// of the diagnostic, the caret among them or not. `None` leaves the diagnostic to the ordinary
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
) -> Option<Claim<WiringConflict>> {
    let caret = Self::byte_range(caret);
    let others: Vec<ByteRange> = labels
        .iter()
        .map(|&label| Self::byte_range(label))
        .filter(|&label| label != caret)
        .collect();
    match conflict_trait {
        ConflictTrait::IsProviderFor => self
            .has_twin_conflict(caret, &others)
            .then_some(Claim::Drop),
        ConflictTrait::Delegate => self
            .classify_table_conflict(caret, &others)
            .map(Claim::Take),
        ConflictTrait::Other => self
            .classify_namespace_conflict(caret, &others)
            .map(Claim::Take),
    }
}

/// Whether the compiler reports the conflict of the `IsProviderFor` impls at `caret` and at one of
/// `others` on another trait too, so that dropping this error leaves one.
///
/// A macro writes an `IsProviderFor` impl beside each entry and each provider's impl, all at one
/// place. Two such impls conflict when the impls beside them do.
///
/// Postcondition: `true` only when an impl of CGP's `IsProviderFor` is at `caret`, and when an impl
/// of one other trait is at `caret` and at one of `others`. An entry that collides with a
/// provider's impl shares no other trait with it, so its error stays.
#[cgp_fn(CanConfirmTwinConflict)]
#[uses(CanListLocalImpls, CanRecognizeProviderMarker)]
#[use_type(HasLocalImplType.{open LocalImpl})]
pub fn has_twin_conflict(&self, caret: ByteRange, others: &[ByteRange]) -> bool {
    let (markers, twins): (Vec<LocalImpl>, Vec<LocalImpl>) = self
        .local_impls_at(caret)
        .into_iter()
        .partition(|found| self.is_provider_marker(found.trait_did));
    if markers.is_empty() || twins.is_empty() {
        return false;
    }
    others.iter().any(|&other| {
        self.local_impls_at(other)
            .iter()
            .any(|found| twins.iter().any(|twin| twin.trait_did == found.trait_did))
    })
}

/// The conflict of the entry at `caret` with one at one of `others`, both of wiring tables, or
/// `None` when either place holds no entry, or when a key that the conflict would name has no
/// wording.
///
/// The compiler labels the earlier impl only when it is local. It names one of another crate, such
/// as a join there, in a note alone, and the decision then cannot say what the key collides with.
///
/// Postcondition: of several entries at one place, the first in the order of
/// [`local_wiring_entries`](CanListWiringEntries::local_wiring_entries) counts, whichever table it
/// is in. The conflict is reported on the table of the entry at `caret`.
#[cgp_fn(CanClassifyTableConflict)]
#[uses(
    CanListWiringEntries,
    CanListLocalImpls,
    CanDescribeKey,
    CanPrintTy,
    CanRelateRedirects,
    CanRelateDirectEntries
)]
#[use_type(
    HasLocalImplType.{open LocalImpl},
    HasWiringEntryType.{open WiringEntry},
    HasConflictSideType.{open ConflictSide},
)]
pub fn classify_table_conflict(
    &self,
    caret: ByteRange,
    others: &[ByteRange],
) -> Option<WiringConflict> {
    let entries = self.local_wiring_entries();
    let entry_at = |range: ByteRange| {
        let impls = self.local_impls_at(range);
        entries
            .iter()
            .find(|entry| impls.iter().any(|found| found.impl_did == entry.impl_did))
    };
    let later = entry_at(caret)?;
    let earlier = others.iter().find_map(|&other| entry_at(other))?;
    let side = |entry: &WiringEntry| ConflictSide {
        impl_did: entry.impl_did,
        key: entry.key,
    };
    let (first, conflicting) = (side(earlier), side(later));

    let table = self.print_ty(later.table);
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
/// Postcondition: of several entries at one place, the first counts. When none of `others` has an
/// entry, the two are the first and the second at `caret`: two attributes of one site, such as two
/// `#[prefix]`, give impls with one span, and the compiler puts both carets there. The conflict is
/// reported on the namespace.
#[cgp_fn(CanClassifyNamespaceConflict)]
#[uses(
    CanListLocalImpls,
    CanRecognizeNamespace,
    CanDescribeNamespace,
    CanDescribeKey,
    CanRelateRedirects,
    CanRelateDirectEntries
)]
#[use_type(HasLocalImplType.{open LocalImpl}, HasConflictSideType.{open ConflictSide})]
pub fn classify_namespace_conflict(
    &self,
    caret: ByteRange,
    others: &[ByteRange],
) -> Option<WiringConflict> {
    let entries_at = |range: ByteRange| {
        self.local_impls_at(range)
            .into_iter()
            .filter(|found| self.is_namespace(found.trait_did))
            .map(|found| ConflictSide {
                impl_did: found.impl_did,
                key: found.self_ty,
            })
    };
    let mut at_caret = entries_at(caret);
    let first_at_caret = at_caret.next()?;
    let (first, conflicting) = match others.iter().find_map(|&other| entries_at(other).next()) {
        Some(first) => (first, first_at_caret),
        None => (first_at_caret, at_caret.next()?),
    };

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
