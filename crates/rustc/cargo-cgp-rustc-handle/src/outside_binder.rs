//! A bound without the `for<'a>` around it.

use rustc_middle::ty::{self, TyCtxt};

/// The trait reference of `clause`, with each lifetime that the clause's own `for<'a>` introduces
/// erased.
///
/// Postcondition: it holds no lifetime of that binder, so it can go into another one, and the
/// solver can be asked about its types. The compiler panics on both with a lifetime that
/// `skip_binder` leaves in.
pub fn trait_ref_outside_binder<'tcx>(
    tcx: TyCtxt<'tcx>,
    clause: ty::PolyTraitClause<'tcx>,
) -> ty::TraitRef<'tcx> {
    tcx.instantiate_bound_regions_with_erased(clause.map_bound(|clause| clause.trait_ref))
}
