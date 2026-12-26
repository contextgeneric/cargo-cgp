//! Deciding whether two conflicting impls are a hand-written one and the blanket impl of a
//! `#[cgp_auto_dispatch]` trait (`[CGP-E023]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanNameType, CanPrintTyByOwnName, CanReadByteRange,
    CanRecognizeLocalType, CanRecognizeNil, CanRecognizeParam, HasLocalImplType, HasSpanType,
    HasTyType, LocalImpl,
};
use cgp::prelude::*;

use crate::{
    AutoDispatchOverlap, CanRecognizeAutoDispatchImpl, CanRecognizeBuiltInType, ConflictingType,
    OverlapTarget,
};

/// The hand-written impl of a `#[cgp_auto_dispatch]` trait that an `E0119` with the carets `carets`
/// is about, whose messages give the type `conflict`, or `None` when the carets do not hold it and
/// the macro's blanket impl alone, or when it is for another kind of type than those below.
///
/// Postcondition: `Some` exactly when two impls of this crate stand at the carets, the macro wrote
/// one of them, and the other is the program's and has an [overlap](OverlapOf::overlap_of).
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
    OverlapOf
)]
#[use_type(HasSpanType.Span, HasLocalImplType.{open LocalImpl})]
pub fn classify_auto_dispatch_overlap(
    &self,
    carets: &[Span],
    conflict: ConflictingType<'_>,
) -> Option<AutoDispatchOverlap> {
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
    self.overlap_of(&blanket, &written, conflict)
}

/// The overlap of the program's impl `written` with the macro's impl `blanket`, or `None` when
/// `written` is for a type parameter, which stands for many types.
///
/// A struct, an enum, a union, or a built-in type is taken as the impl writes it. The messages give
/// the type behind an associated type, since the compiler cannot be asked for it here: it is
/// comparing the impls of a trait, and a question about another impl could lead back to them. An
/// associated type is left when the messages name no type.
#[cgp_fn]
#[uses(
    CanNameType,
    CanRecognizeNil,
    CanRecognizeLocalType,
    CanRecognizeBuiltInType,
    CanRecognizeParam,
    CanNameItem,
    CanPrintTyByOwnName
)]
#[use_type(HasTyType.Ty, HasLocalImplType.{open LocalImpl})]
pub fn overlap_of(
    &self,
    blanket: &LocalImpl,
    written: &LocalImpl,
    conflict: ConflictingType<'_>,
) -> Option<AutoDispatchOverlap> {
    let ty: Ty = written.self_ty;
    let own = || self.print_ty_by_own_name(ty);
    let (target, self_ty) = if self.is_built_in_type(ty) {
        (OverlapTarget::BuiltIn, own())
    } else if self.is_nil(ty) {
        (OverlapTarget::Nil, own())
    } else if self.is_local_type(ty) {
        (OverlapTarget::Extensible, own())
    } else if self.type_name(ty).is_some() {
        // Only a struct, an enum, or a union has a name.
        (OverlapTarget::Foreign, own())
    } else if self.is_type_param(ty) {
        return None;
    } else {
        let target = match conflict.is_open {
            true => OverlapTarget::Associated,
            false => OverlapTarget::Extensible,
        };
        (target, conflict.text?.to_owned())
    };
    Some(AutoDispatchOverlap {
        trait_name: self.item_name(blanket.trait_did),
        self_ty,
        target,
    })
}
