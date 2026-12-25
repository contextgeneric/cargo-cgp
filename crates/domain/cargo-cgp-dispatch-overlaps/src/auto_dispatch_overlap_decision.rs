//! Deciding whether two conflicting impls are a hand-written one and the blanket impl of a
//! `#[cgp_auto_dispatch]` trait (`[CGP-E023]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanNameType, CanPrintTyByOwnName, CanReadByteRange,
    CanRecognizeLocalType, CanRecognizeNil, HasLocalImplType, HasSpanType, LocalImpl,
};
use cgp::prelude::*;

use crate::{AutoDispatchOverlap, CanRecognizeWalkBound, OverlapTarget};

/// The hand-written impl of a `#[cgp_auto_dispatch]` trait that an `E0119` with the carets `carets`
/// is about, or `None` when the carets do not hold it and the macro's blanket impl alone, or when
/// it is for another kind of type than those below.
///
/// The macro's impl is known by its bound on a dispatch walk. An impl of the program that names the
/// hidden walk itself is therefore taken for the macro's when it conflicts with another impl of the
/// program.
///
/// Postcondition: `Some` exactly when two impls of this crate stand at the carets, one of them has
/// a bound on a dispatch walk, and the other has none and is for a struct, an enum, or a union. A
/// type that the impl names through an associated type does not count, whatever it stands for.
/// Neither the order of the carets nor that of the impls matters, and an impl that stands at
/// several carets counts once.
///
/// The trait is the one of the impl with the bound. Both impls are of one trait (assumed from
/// rustc, whose `E0119` names one).
#[cgp_fn]
#[uses(
    CanReadByteRange,
    CanListLocalImpls,
    CanRecognizeWalkBound,
    CanNameType,
    CanRecognizeNil,
    CanRecognizeLocalType,
    CanNameItem,
    CanPrintTyByOwnName
)]
#[use_type(HasSpanType.Span, HasLocalImplType.{open LocalImpl})]
pub fn classify_auto_dispatch_overlap(&self, carets: &[Span]) -> Option<AutoDispatchOverlap> {
    let mut impls: Vec<LocalImpl> = Vec::new();
    for &caret in carets {
        for found in self.local_impls_at(Self::byte_range(caret)) {
            if impls.iter().all(|known| known.impl_did != found.impl_did) {
                impls.push(found);
            }
        }
    }
    let [first, second]: [LocalImpl; 2] = impls.try_into().ok()?;
    let (blanket, written) = match (
        self.has_walk_bound(first.impl_did),
        self.has_walk_bound(second.impl_did),
    ) {
        (true, false) => (first, second),
        (false, true) => (second, first),
        _ => return None,
    };
    // Only a struct, an enum, or a union has a name.
    self.type_name(written.self_ty)?;
    let target = if self.is_nil(written.self_ty) {
        OverlapTarget::Nil
    } else if self.is_local_type(written.self_ty) {
        OverlapTarget::Extensible
    } else {
        OverlapTarget::Foreign
    };
    Some(AutoDispatchOverlap {
        trait_name: self.item_name(blanket.trait_did),
        self_ty: self.print_ty_by_own_name(written.self_ty),
        target,
    })
}
