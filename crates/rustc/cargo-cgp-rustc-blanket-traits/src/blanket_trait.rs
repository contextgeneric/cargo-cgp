//! Recognizing a `#[cgp_fn]` or `#[blanket_trait]` blanket trait by its blanket's evidence of CGP.

use cargo_cgp_item_names::CGP_CRATES;
use cargo_cgp_rustc_components::is_consumer_trait;
use cargo_cgp_rustc_handle::is_cgp_crate_trait;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// Whether `def_id` is a **blanket trait**: one carrying a blanket impl over a bare context
/// parameter, the shape `#[cgp_fn]` and `#[blanket_trait]` generate, whose blanket genuinely
/// depends on CGP ([`blanket_depends_on_cgp`]), wherever the trait is defined. A trait one of
/// [`CGP_CRATES`] defines is excluded. A CGP consumer trait also matches; callers that care test
/// [`consumer_provider_trait`](cargo_cgp_rustc_components::consumer_provider_trait) separately.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md`.
pub fn is_blanket_trait(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    !CGP_CRATES.contains(&tcx.crate_name(def_id.krate).as_str())
        && has_blanket_impl(tcx, def_id)
        && blanket_depends_on_cgp(tcx, def_id, 0)
}

/// Whether `def_id` is a trait carrying at least one blanket impl.
pub fn has_blanket_impl(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    tcx.is_trait(def_id) && !tcx.trait_impls_of(def_id).blanket_impls().is_empty()
}

/// How far the CGP-evidence search follows one trait's blanket bounds into another's. A
/// composed chain (`Describe` → `HasName` → `HasField`) is a few links at most, and the bound is
/// also what stops a pair of traits that depend on each other from looping.
pub const MAX_BLANKET_TRAIT_DEPTH: u32 = 4;

/// Whether a blanket-impl trait's blanket actually depends on CGP: the positive evidence a trait
/// needs before it is read as a blanket trait. A bound qualifies when its trait comes
/// from one of [`CGP_CRATES`] (`HasField` above all), is a CGP consumer trait (recognized
/// structurally in any crate), or is itself such a blanket trait, followed to
/// [`MAX_BLANKET_TRAIT_DEPTH`].
pub fn blanket_depends_on_cgp(tcx: TyCtxt<'_>, def_id: DefId, depth: u32) -> bool {
    if depth >= MAX_BLANKET_TRAIT_DEPTH {
        return false;
    }
    tcx.trait_impls_of(def_id)
        .blanket_impls()
        .iter()
        .any(|&blanket| {
            tcx.clauses_of(blanket)
                .clauses
                .iter()
                .filter_map(|(clause, _)| clause.as_trait_clause())
                .any(|bound| {
                    let bound_did = bound.def_id();
                    is_cgp_crate_trait(tcx, bound_did)
                        || is_consumer_trait(tcx, bound_did)
                        || (has_blanket_impl(tcx, bound_did)
                            && blanket_depends_on_cgp(tcx, bound_did, depth + 1))
                })
        })
}
