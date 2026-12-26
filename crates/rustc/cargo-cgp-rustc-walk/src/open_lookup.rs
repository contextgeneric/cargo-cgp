//! Cutting the open end off the path that a look-up is by.

use cargo_cgp_facts::HasObligationType;
use cargo_cgp_rustc_handle::{HasTcx, trait_ref_outside_binder};
use cargo_cgp_rustc_solver::may_hold_for_some_unknown;
use cargo_cgp_rustc_spine::trim_unknown_path_tail;
use cargo_cgp_walk::{OpenLookupTrimmer, OpenLookupTrimmerComponent};
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt, Upcast as _};

/// `pred`, an unmet `DelegateComponent` obligation, with any trailing unknown segments trimmed off
/// a redirect-path key.
///
/// The trim makes a call-site-anchored redirect reportable. A `RedirectLookup` keys on the path
/// *plus the component's parameters*, so a lookup recovered from a call whose input is inferred
/// carries that placeholder as the path's last segment: the leaf would name an entry the programmer
/// could not write, and would be dropped as unknowable before it was ever shown. Trimming leaves
/// the path they can actually wire ([`trim_unknown_path_tail`]). The trimmed leaf claims the
/// context has no entry under that path for *any* value of the unknown, so it is kept only when the
/// lookup may hold for none ([`may_hold_for_some_unknown`]); otherwise `pred` is returned
/// untrimmed, and the placeholder it carries drops it.
pub fn trim_open_lookup<'tcx>(
    tcx: TyCtxt<'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
) -> ty::PolyTraitClause<'tcx> {
    let trait_ref = trait_ref_outside_binder(tcx, pred);
    let key = trait_ref.args.type_at(1);
    let Some(trimmed) = trim_unknown_path_tail(tcx, key) else {
        return pred;
    };
    if may_hold_for_some_unknown(tcx, pred) {
        return pred;
    }
    let args: [ty::GenericArg<'tcx>; 2] = [trait_ref.self_ty().into(), trimmed.into()];
    let trait_ref = ty::TraitRef::new(tcx, trait_ref.def_id, args);
    ty::Binder::dummy(trait_ref).upcast(tcx)
}

/// Trims the path of the key, as [`trim_open_lookup`] does.
#[cgp_impl(new TrimUnknownTail)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> OpenLookupTrimmer {
    fn trim_open_lookup(&self, lookup: Obligation) -> Obligation {
        trim_open_lookup(self.tcx(), lookup)
    }
}
