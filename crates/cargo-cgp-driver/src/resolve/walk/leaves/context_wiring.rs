//! The unmet `DelegateComponent` lookups on the context, and the tables its entries forward to.

use cargo_cgp_facts::{CanCheckHolds as _, CanReadImplObligations as _, HasObligationType};
use cargo_cgp_walk::{
    CanRecognizeTableLookup as _, CanTrimOpenLookup as _, OpenLookupTrimmer,
    OpenLookupTrimmerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};

use crate::resolve::ctx::RustcCx;
use crate::resolve::query::{HasTcx, may_hold_for_some_unknown, trim_unknown_path_tail};
use crate::resolve::walk::asked_parts;

/// The unmet `DelegateComponent` lookups on *another* table that the context's own entry for
/// `pred`'s key forwards to, the `where Table: DelegateComponent<Key>` bound a `Key -> Table` entry
/// generates. Empty when the context has no such entry, so its missing wiring stands.
pub fn delegated_table_lookups<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Vec<ty::PolyTraitClause<'tcx>> {
    let Some(children) = cx.impl_obligations(pred) else {
        return Vec::new();
    };
    children
        .into_iter()
        .filter(|child| {
            let asked = asked_parts(cx, *child);
            cx.is_table_lookup(asked.trait_did) && asked.owner != context && !cx.holds(*child)
        })
        .collect()
}

/// The unmet `DelegateComponent` obligation to report when `pred` is one **on the context**, by the
/// key that the program can write an entry for ([`trim_open_lookup`]), or `None` when `pred` is not
/// one.
pub fn missing_context_wiring<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let asked = asked_parts(cx, pred);
    (cx.is_table_lookup(asked.trait_did) && asked.owner == context)
        .then(|| cx.trim_open_lookup(pred))
}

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
    let trait_ref = pred.skip_binder().trait_ref;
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
