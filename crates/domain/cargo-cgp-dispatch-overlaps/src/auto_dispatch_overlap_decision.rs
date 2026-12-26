//! Deciding whether two conflicting impls are a hand-written one and the blanket impl of a
//! `#[cgp_auto_dispatch]` trait (`[CGP-E023]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanNameType, CanPrintTyByOwnName, CanReadByteRange,
    CanRecognizeLocalType, CanRecognizeNil, CanRecognizeParam, HasLocalImplType, HasSpanType,
    HasTyType, LocalImpl,
};
use cargo_cgp_trait_misuse::is_instance_of_type;
use cgp::prelude::*;

use crate::{
    AutoDispatchOverlap, CanRecognizeAutoDispatchImpl, CanRecognizeBuiltInType, NamedConflict,
    OverlapTarget,
};

/// The hand-written impl of a `#[cgp_auto_dispatch]` trait that an `E0119` with the carets `carets`
/// is about, whose messages describe it as `conflict`, or `None` when the carets do not hold it
/// with the macro's blanket impl of its trait.
///
/// The impls that one macro of the program writes share their places, so the carets can hold
/// several of the program's impls, and several blanket impls too. The error is then about one
/// [overlap](OverlapOf::overlap_of) of many:
///
/// - When all of the overlaps read alike, the answer is that one, as for the same impl beside a
///   trait that a macro writes twice.
/// - Otherwise the answer is the one on the type that `conflict` names, its lifetimes aside. An
///   impl for an associated type comes last, since only the messages say what that stands for.
///   There is none when two of them differ on one type.
///
/// Of several overlaps, the answer has the names that `conflict` gives to the trait and the type.
/// Two errors at one place would otherwise read alike where only a path tells them apart, as
/// `first::HasArea` and `second::HasArea`, and one of them would be dropped as a repeat.
///
/// Neither the order of the carets nor that of the impls matters, and an impl that stands at
/// several carets counts once.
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
    conflict: NamedConflict<'_>,
) -> Option<AutoDispatchOverlap> {
    let mut impls: Vec<LocalImpl> = Vec::new();
    for &caret in carets {
        for found in self.local_impls_at(Self::byte_range(caret)) {
            if impls.iter().all(|known| known.impl_did != found.impl_did) {
                impls.push(found);
            }
        }
    }
    let (blankets, written): (Vec<LocalImpl>, Vec<LocalImpl>) = impls
        .into_iter()
        .partition(|found| self.is_auto_dispatch_impl(found.impl_did));
    let overlaps: Vec<Option<ImplOverlap>> = written
        .iter()
        .filter(|found| {
            let mut blankets = blankets.iter();
            blankets.any(|blanket| blanket.trait_did == found.trait_did)
        })
        .map(|found| self.overlap_of(found, conflict))
        .collect();
    let is_one_of_several = overlaps.len() > 1;
    let overlap = overlap_on(overlaps, conflict.self_ty)?;
    if !is_one_of_several {
        return Some(overlap);
    }
    Some(AutoDispatchOverlap {
        trait_name: conflict
            .trait_name
            .map_or(overlap.trait_name, str::to_owned),
        self_ty: conflict.self_ty.map_or(overlap.self_ty, str::to_owned),
        target: overlap.target,
    })
}

/// The one of `overlaps` that an error on the type `named` is about, as
/// [`classify_auto_dispatch_overlap`](ClassifyAutoDispatchOverlap::classify_auto_dispatch_overlap)
/// chooses it. An impl that has no overlap to report is `None` among them, and the error can be
/// about it too.
fn overlap_on(
    overlaps: Vec<Option<ImplOverlap>>,
    named: Option<&str>,
) -> Option<AutoDispatchOverlap> {
    let one_of = |mut overlaps: Vec<AutoDispatchOverlap>| {
        let first = overlaps.pop()?;
        overlaps
            .iter()
            .all(|other| *other == first)
            .then_some(first)
    };
    let all: Option<Vec<_>> = overlaps
        .iter()
        .map(|found| Some(found.as_ref()?.overlap.clone()))
        .collect();
    if let Some(only) = all.and_then(one_of) {
        return Some(only);
    }
    let named = named?;
    let (written, associated): (Vec<_>, Vec<_>) = overlaps
        .into_iter()
        .flatten()
        .filter(|found| is_instance_of_type(named, &found.overlap.self_ty, &[]))
        .partition(|found| found.is_written);
    let chosen = if written.is_empty() {
        associated
    } else {
        written
    };
    one_of(chosen.into_iter().map(|found| found.overlap).collect())
}

/// An overlap that an impl of the program has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplOverlap {
    /// The overlap.
    pub overlap: AutoDispatchOverlap,
    /// Whether the impl writes its type itself, and not through an associated type.
    pub is_written: bool,
}

/// The overlap of the program's impl `written` with the macro's blanket impl of its trait, or
/// `None` when `written` is for a type parameter, which stands for many types.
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
pub fn overlap_of(&self, written: &LocalImpl, conflict: NamedConflict<'_>) -> Option<ImplOverlap> {
    let ty: Ty = written.self_ty;
    let (target, associated) = if self.is_built_in_type(ty) {
        (OverlapTarget::BuiltIn, None)
    } else if self.is_nil(ty) {
        (OverlapTarget::Nil, None)
    } else if self.is_local_type(ty) {
        (OverlapTarget::Extensible, None)
    } else if self.type_name(ty).is_some() {
        // Only a struct, an enum, or a union has a name.
        (OverlapTarget::Foreign, None)
    } else if self.is_type_param(ty) {
        return None;
    } else {
        let target = match conflict.is_open {
            true => OverlapTarget::Associated,
            false => OverlapTarget::Extensible,
        };
        (target, Some(conflict.self_ty?.to_owned()))
    };
    Some(ImplOverlap {
        is_written: associated.is_none(),
        overlap: AutoDispatchOverlap {
            trait_name: self.item_name(written.trait_did),
            self_ty: associated.unwrap_or_else(|| self.print_ty_by_own_name(ty)),
            target,
        },
    })
}
