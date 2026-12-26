//! Surfacing an associated-type mismatch the trait-clause walk cannot see.

use cargo_cgp_facts::{
    HasDefIdType, HasObligationType, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    ProjectionMismatch,
};
use cargo_cgp_item_names::{CGP_FIELD_CRATE, HAS_FIELD_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, is_cgp_item};
use cargo_cgp_walk::{ProjectionMismatchFinder, ProjectionMismatchFinderComponent};
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, TypingMode, Upcast as _};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::ObligationCtxt;

use crate::holds::{holds, holds_projection};
use crate::{impls_concrete_first, match_impl};

/// When the impl that satisfies `pred`'s trait obligation carries an unmet associated-type
/// projection, return it. The walk's trait clauses do not lead to such a failure, since the trait
/// of the projection holds. Another clause of the impl can be unmet beside it. This covers two
/// shapes of the same failure: a `HasField` value type (a field present with the wrong type) and
/// any other associated type, most often a CGP [abstract
/// type](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/abstract-types.md)
/// a provider pinned with the `#[use_type(Trait.{Assoc = Concrete})]` equality form while the
/// context bound it to something else. `None` when the impl carries no unmet projection.
///
/// A `HasField` projection wins when the impl carries both, because a field's value type is the
/// more specific classification and the one whose leaf can name the struct field to fix; the walk
/// reports a single leaf per node either way, as it always has.
///
/// Matches each impl as [`impl_where_obligations`](super::impl_where_obligations) does
/// ([`match_impl`]), but keeps the projection predicates rather than the trait ones, and leaves
/// each projection un-normalized so its `<.. as Trait>::Assoc` alias survives for the hold check.
pub fn projection_mismatch<'tcx>(
    tcx: TyCtxt<'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
) -> Option<ProjectionMismatch<RustcFactTypes<'tcx>>> {
    // Prefer a concrete-`Self` impl, falling back to a blanket, exactly as
    // `impl_where_obligations` does. For a provider trait both the concrete provider impl (which
    // carries the projection) and the delegation blanket (`impl<.., P> Provider<..> for P`, which
    // does not) unify with the obligation, and only the concrete one is authoritative, matching the
    // blanket first would wrongly report no mismatch. But a getter trait's *only* impl is itself a
    // blanket (`impl<C: HasField<..>> HasName for C`), and that one *does* carry the projection, so
    // a blanket is deferred, not skipped outright.
    for impl_did in impls_concrete_first(tcx, pred.def_id()) {
        if let Some(result) = impl_projection_mismatch(tcx, pred, impl_did) {
            return result;
        }
    }
    None
}

/// Test one impl for [`projection_mismatch`]: `None` when the impl does not unify with `pred`,
/// `Some(None)` when it unifies but carries no unmet projection, and `Some(Some(mismatch))` for the
/// unmet projection it does carry.
fn impl_projection_mismatch<'tcx>(
    tcx: TyCtxt<'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    impl_did: DefId,
) -> Option<Option<ProjectionMismatch<RustcFactTypes<'tcx>>>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let impl_args = match_impl(&ocx, pred.map_bound(|p| p.trait_ref), impl_did)?;

    // Keep each projection un-normalized so its `<.. as Trait>::Assoc` alias survives;
    // `skip_norm_wip` unwraps without normalizing, unlike the `ocx.normalize` the trait-clause walk
    // uses.
    let clauses = tcx
        .clauses_of(impl_did)
        .instantiate(tcx, impl_args)
        .into_iter()
        .map(|(predicate, _)| infcx.deeply_resolve_ignoring_regions(predicate.skip_norm_wip()));
    // Unified with the impl; report whatever mismatch it carried, if any.
    Some(unmet_projection(tcx, clauses))
}

/// The first unmet associated-type projection among an impl's instantiated `clauses`: a `HasField`
/// value type before any other associated type, since its leaf can name the struct field to fix.
/// `None` when there is none.
///
/// Two kinds of unmet projection are passed over. One holds a type that nothing settles, an
/// inference variable or a placeholder. The other rests on an associated type whose trait does not
/// hold, its own or one inside its types, so it fails for that trait.
///
/// Postcondition: the mismatch holds no lifetime of the clause's own `for<'a>`, which is erased.
pub fn unmet_projection<'tcx>(
    tcx: TyCtxt<'tcx>,
    clauses: impl IntoIterator<Item = ty::Clause<'tcx>>,
) -> Option<ProjectionMismatch<RustcFactTypes<'tcx>>> {
    let mut fallback: Option<ProjectionMismatch<RustcFactTypes<'tcx>>> = None;
    for clause in clauses {
        // An unconstrained impl parameter leaves inference vars behind; such a projection
        // cannot be re-checked in a fresh context, so skip it (regions are erased below). A
        // placeholder stands for a type that the walk does not know, so nothing is known of a
        // projection that holds one either.
        if clause.has_non_region_infer() || clause.has_placeholders() {
            continue;
        }
        let Some(proj) = tcx
            .erase_and_anonymize_regions(clause)
            .as_projection_clause()
        else {
            continue;
        };
        let projection = proj.skip_binder().projection_term;
        // Only a trait's associated *type* projection is classifiable here: an opaque, inherent, or
        // const alias has no `Trait::Assoc` to name, and the accessors below would panic on one.
        if !matches!(projection.kind, ty::AliasTermKind::ProjectionTy { .. }) {
            continue;
        }
        let Some(expected) = proj.skip_binder().term.as_type() else {
            continue;
        };
        // The solver query is the expensive step, so it runs last, after the cheap structural
        // filters have discarded everything that could not be a reportable mismatch anyway.
        if holds_projection(tcx, proj) {
            continue;
        }
        // The mismatch leaves the binder, so the lifetimes that it introduces are erased.
        let projection = tcx.instantiate_bound_regions_with_erased(proj.rebind(projection));
        let expected = tcx.instantiate_bound_regions_with_erased(proj.rebind(expected));
        let trait_ref = projection.trait_ref(tcx);
        if !holds_trait(tcx, trait_ref) || !projections_hold(tcx, trait_ref, expected) {
            continue;
        }
        let mismatch = ProjectionMismatch::<RustcFactTypes<'_>> {
            trait_ref,
            trait_did: trait_ref.def_id,
            owner: trait_ref.self_ty(),
            assoc_did: projection.expect_projection_def_id(),
            // Built non-rigid so the leaf's normalization is allowed to reduce it; a rigid alias
            // would come back unchanged under the next-generation solver, which the tool turns on.
            alias: Ty::new_alias(tcx, ty::IsRigid::No, projection.expect_ty()),
            expected,
        };
        // A `HasField` value type is the more specific classification, so it wins outright; any
        // other associated type is remembered and reported only if no `HasField` one turns up.
        if is_cgp_item(tcx, mismatch.trait_did, HAS_FIELD_TRAIT, CGP_FIELD_CRATE) {
            return Some(mismatch);
        }
        fallback.get_or_insert(mismatch);
    }
    fallback
}

/// Whether the trait of each associated type among the arguments of `trait_ref` and in `expected`
/// holds. An associated type whose trait does not hold stands for no type, so a comparison with it
/// fails for that trait alone.
///
/// Precondition: neither argument holds a lifetime of a `for<'a>` around it.
fn projections_hold<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    expected: Ty<'tcx>,
) -> bool {
    let types = trait_ref.args.types().chain([expected]);
    types.flat_map(|ty| ty.walk()).all(|part| {
        let Some(ty::Alias(_, alias)) = part.as_type().map(|ty| ty.kind()) else {
            return true;
        };
        // One inside a function pointer or a `dyn` type can hold a lifetime of that type.
        !matches!(alias.kind, ty::AliasTyKind::Projection { .. })
            || alias.has_escaping_bound_vars()
            || holds_trait(tcx, alias.trait_ref(tcx))
    })
}

/// Whether the trait of `trait_ref` holds.
fn holds_trait<'tcx>(tcx: TyCtxt<'tcx>, trait_ref: ty::TraitRef<'tcx>) -> bool {
    holds(tcx, ty::Binder::dummy(trait_ref).upcast(tcx))
}

/// Asks the solver about each associated type that the impl requires, as [`projection_mismatch`]
/// does.
#[cgp_impl(new CheckProjectionsOfImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl<'tcx> ProjectionMismatchFinder {
    fn projection_mismatch(&self, obligation: Obligation) -> Option<ProjectionMismatch> {
        projection_mismatch(self.tcx(), obligation)
    }
}
