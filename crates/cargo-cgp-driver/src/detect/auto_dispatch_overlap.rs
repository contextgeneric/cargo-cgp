//! Recognizing a hand-written impl that overlaps a `#[cgp_auto_dispatch]` trait's blanket impl.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_dispatch_overlaps::{AutoDispatchOverlap, OverlapTarget};
use cargo_cgp_item_names::{CGP_BASE_TYPES_CRATE, NIL_TYPE};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::resolve::query::{dispatch_walk_method, is_cgp_item, local_trait_impls, same_range};

/// Classify an `E0119` whose carets are `spans` as a hand-written impl beside a
/// `#[cgp_auto_dispatch]` trait's blanket impl, or `None` when the carets do not hold exactly that
/// pair, so rustc's error stays.
///
/// Postcondition: `Some` only when exactly two local impls sit at the carets, one of them bounded
/// by a dispatch walk, as the blanket impl that makes its trait a `#[cgp_auto_dispatch]` trait is,
/// and the other an impl without that bound whose `Self` is a struct, an enum, or a union. Both
/// impls are of one trait (assumed from rustc, whose `E0119` names one trait).
pub fn classify_auto_dispatch_overlap(
    tcx: TyCtxt<'_>,
    spans: &[Span],
) -> Option<AutoDispatchOverlap> {
    let at_carets: Vec<DefId> = local_trait_impls(tcx)
        .map(|local| local.to_def_id())
        .filter(|&impl_did| {
            let def_span = tcx.def_span(impl_did);
            spans.iter().any(|&span| same_range(def_span, span))
        })
        .collect();
    let &[first, second] = at_carets.as_slice() else {
        return None;
    };
    let (blanket, written) = match (
        is_dispatch_blanket(tcx, first),
        is_dispatch_blanket(tcx, second),
    ) {
        (true, false) => (first, second),
        (false, true) => (second, first),
        _ => return None,
    };
    let trait_did = tcx.impl_trait_ref(blanket).skip_binder().def_id;
    let self_ty = tcx.impl_trait_ref(written).skip_binder().self_ty();
    let ty::Adt(def, _) = self_ty.kind() else {
        return None;
    };
    let target = if is_cgp_item(tcx, def.did(), NIL_TYPE, CGP_BASE_TYPES_CRATE) {
        OverlapTarget::Nil
    } else if def.did().is_local() {
        OverlapTarget::Extensible
    } else {
        OverlapTarget::Foreign
    };
    Some(AutoDispatchOverlap {
        trait_name: tcx.item_name(trait_did).to_string(),
        self_ty: with_forced_trimmed_paths!(self_ty.to_string()),
        target,
    })
}

/// Whether `impl_did` is bounded by a dispatch walk, as the blanket impl that
/// `#[cgp_auto_dispatch]` writes is. A program's own impl does not name the walk's hidden trait
/// (assumed from the walk's reserved `__CgpDispatchWalk__` name).
fn is_dispatch_blanket(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    tcx.clauses_of(impl_did)
        .instantiate_identity(tcx)
        .into_iter()
        .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
        .any(|clause| dispatch_walk_method(tcx, clause.def_id()).is_some())
}
