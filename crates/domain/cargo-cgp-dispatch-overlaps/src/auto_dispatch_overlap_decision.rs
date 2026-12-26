//! Deciding whether two conflicting impls are a hand-written one and the blanket impl of a
//! `#[cgp_auto_dispatch]` trait (`[CGP-E023]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanNameType, CanPrintTyByOwnName, CanReadByteRange,
    CanRecognizeLocalType, CanRecognizeNil, HasLocalImplType, HasSpanType, HasTyType, LocalImpl,
};
use cgp::prelude::*;

use crate::{
    AutoDispatchOverlap, CanRecognizeAutoDispatchImpl, CanRecognizeBuiltInType, OverlapTarget,
};

/// The hand-written impl of a `#[cgp_auto_dispatch]` trait that an `E0119` with the carets `carets`
/// is about, or `None` when the carets do not hold it and the macro's blanket impl alone, or when
/// it is for another kind of type than those below.
///
/// Postcondition: `Some` exactly when two impls of this crate stand at the carets, the macro wrote
/// one of them, and the other is the program's and has an [`OverlapTarget`]. A
/// type that the impl names through an associated type does not count, whatever it stands for.
/// Neither the order of the carets nor that of the impls matters, and an impl that stands at
/// several carets counts once.
///
/// The trait is the one of the macro's impl. Both impls are of one trait (assumed from
/// rustc, whose `E0119` names one).
#[cgp_fn]
#[uses(
    CanReadByteRange,
    CanListLocalImpls,
    CanRecognizeAutoDispatchImpl,
    OverlapTargetOf,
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
        self.is_auto_dispatch_impl(first.impl_did),
        self.is_auto_dispatch_impl(second.impl_did),
    ) {
        (true, false) => (first, second),
        (false, true) => (second, first),
        _ => return None,
    };
    let target = self.overlap_target_of(written.self_ty)?;
    Some(AutoDispatchOverlap {
        trait_name: self.item_name(blanket.trait_did),
        self_ty: self.print_ty_by_own_name(written.self_ty),
        target,
    })
}

/// What the type `ty` of an impl is to the overlap, or `None` for a type parameter, which stands
/// for many types, and for an associated type.
#[cgp_fn]
#[uses(
    CanNameType,
    CanRecognizeNil,
    CanRecognizeLocalType,
    CanRecognizeBuiltInType
)]
#[use_type(HasTyType.Ty)]
pub fn overlap_target_of(&self, ty: Ty) -> Option<OverlapTarget> {
    if self.is_built_in_type(ty) {
        return Some(OverlapTarget::BuiltIn);
    }
    // Only a struct, an enum, or a union has a name.
    self.type_name(ty)?;
    Some(if self.is_nil(ty) {
        OverlapTarget::Nil
    } else if self.is_local_type(ty) {
        OverlapTarget::Extensible
    } else {
        OverlapTarget::Foreign
    })
}
