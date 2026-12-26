//! Reading the type an owner actually supplies for a projected associated type.

use cargo_cgp_facts::{HasTyType, ProjectionResolver, ProjectionResolverComponent};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, TypingMode, Unnormalized};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// The concrete type `projection` resolves to (`String` for `<App as HasErrorType>::Error` on a
/// context that wired `UseType<String>`), or `None` when it does not reduce to one. This is the
/// mismatch leaf's *actual* side, the counterpart of the *expected* type read off the failing
/// projection, and it is the general form of the query for the type of a struct's field that a
/// `HasField` value has.
///
/// It is read by asking the trait solver to normalize the alias, which is exactly how the owner's
/// choice is recorded: an abstract type wired to `UseType<T>` resolves through the blanket impl
/// `#[cgp_type]` generates, and a hand-written `impl HasErrorType for App { type Error = String; }`
/// resolves through that impl, so both forms are read the same way with no wiring-shape special
/// case. Only a **fully concrete** result is kept: an alias or inference variable left over means
/// the owner's choice is not pinned down, and reporting a half-resolved type would mislead.
///
/// The obligations normalization registers are deliberately *not* discharged: the question is what
/// the owner supplies, not whether supplying it is well-formed, and the answer is used only to
/// render one side of a message. An ambiguous normalization leaves an inference variable behind and
/// so is rejected by the concreteness check above, which is the guard that matters here.
///
/// The normalization runs in its own throwaway `InferCtxt`, and only a type without an inference
/// variable crosses back out of it, so it cannot leak one into the walk's contexts (the
/// cross-context contamination hazard in
/// `cgp-knowledge-base/cargo-cgp/implementation/panic-hazards.md`).
pub fn projected_type<'tcx>(tcx: TyCtxt<'tcx>, alias: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let param_env = ty::ParamEnv::empty();
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);

    let normalized = ocx.normalize(
        &ObligationCause::dummy(),
        param_env,
        Unnormalized::new_wip(alias),
    );
    let normalized =
        tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(normalized));

    // A still-aliased or inference-laden result means the projection did not reduce, so there is no
    // actual type to report.
    if normalized.has_non_region_infer() || matches!(normalized.kind(), ty::Alias(..)) {
        return None;
    }
    Some(normalized)
}

/// `ty`, a type over the parameters of `definition`, with each associated type in it replaced by
/// the type that it stands for under the bounds that `definition` declares. One that they leave
/// open, as `T::Item`, stays. `None` when the solver cannot tell what one stands for. Lifetimes are
/// erased.
///
/// Precondition: `ty` has no lifetime that is bound outside it.
pub fn normalized_under<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    definition: DefId,
) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let normalized = ObligationCtxt::new(&infcx).normalize(
        &ObligationCause::dummy(),
        tcx.param_env(definition),
        Unnormalized::new_wip(ty),
    );
    let normalized = infcx.deeply_resolve_ignoring_regions(normalized);
    (!normalized.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(normalized))
}

/// Has the trait solver normalize the type, as [`projected_type`] does.
#[cgp_impl(new NormalizeProjection)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ProjectionResolver {
    fn resolve_projection(&self, ty: Ty) -> Option<Ty> {
        projected_type(self.tcx(), ty)
    }
}
