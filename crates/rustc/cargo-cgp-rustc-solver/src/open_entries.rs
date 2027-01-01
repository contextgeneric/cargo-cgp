//! The provider of a lookup that an entry with an unresolved key keeps open.

use cargo_cgp_item_names::DELEGATE_ASSOC;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::ErrorGuaranteed;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::{header_unifies, match_impl, most_special_impl, written_order_clauses};

/// The provider that the lookup `lookup`, a `Table: DelegateComponent<Key>`, gives beside an entry
/// whose key or table does not resolve. Such an entry fits every key, so the compiler finds two
/// entries for a key that has one, and settles on neither.
///
/// The provider is that of the entry with the most special header among those that resolve, by the
/// rule of [`matched_impl`](crate::matched_impl), so an entry of the table comes before a namespace
/// that the table joins. It is the error type when no such entry gives a provider: the table has
/// none for the key, or has one that only forwards the key or joins a namespace, and finds nothing
/// there.
///
/// Precondition: `lookup` holds no inference variable, for which a placeholder can stand, and no
/// associated type that the program settles.
/// Postcondition: `None` exactly when no entry with an unresolved type in its header fits the
/// lookup. Otherwise the type holds no inference variable, and is no associated type itself. Its
/// arguments can hold one that the compiler leaves open. An example is the type of a `UseType` that
/// goes through another lookup beside the unresolved entry.
pub fn delegate_beside_error<'tcx>(
    tcx: TyCtxt<'tcx>,
    lookup: ty::TraitRef<'tcx>,
) -> Option<Ty<'tcx>> {
    let asked = ty::Binder::dummy(lookup);
    // Most programs have no unresolved entry, so the others are compared only beside one.
    let (unresolved, resolved): (Vec<_>, Vec<_>) = tcx
        .all_impls(lookup.def_id)
        .map(|entry| (entry, header_error(tcx, entry)))
        .partition(|(_, error)| error.is_some());
    let reported = unresolved
        .into_iter()
        .find(|&(entry, _)| header_unifies(tcx, asked, entry))
        .and_then(|(_, error)| error)?;
    let fitting = resolved
        .into_iter()
        .map(|(entry, _)| entry)
        .filter(|&entry| header_unifies(tcx, asked, entry));
    let settled =
        most_special_impl(tcx, fitting).and_then(|entry| settled_delegate(tcx, lookup, entry));
    Some(settled.unwrap_or_else(|| Ty::new_error(tcx, reported)))
}

/// The error of some unresolved entry in the program, when no entry at all fits the lookup
/// `lookup`. `None` when an entry fits, or when every entry resolves. In a program whose keys all
/// resolve, the compiler reports the missing entry. Beside an unresolved key, it can report an
/// overflow instead.
///
/// Precondition: that of [`delegate_beside_error`].
pub fn missing_entry_beside_error<'tcx>(
    tcx: TyCtxt<'tcx>,
    lookup: ty::TraitRef<'tcx>,
) -> Option<ErrorGuaranteed> {
    let mut entries = tcx.all_impls(lookup.def_id);
    let reported = entries.find_map(|entry| header_error(tcx, entry))?;
    let asked = ty::Binder::dummy(lookup);
    let mut entries = tcx.all_impls(lookup.def_id);
    (!entries.any(|entry| header_unifies(tcx, asked, entry))).then_some(reported)
}

/// The error that the compiler reported for a type in the header of the impl `entry`, or `None`
/// when every type there resolves. An error on a lifetime leaves the types as they are.
fn header_error(tcx: TyCtxt<'_>, entry: DefId) -> Option<ErrorGuaranteed> {
    let header = tcx.impl_trait_ref(entry).skip_binder();
    header.non_region_error_reported().err()
}

/// The `Delegate` of `entry` for `lookup`, or `None` while the program leaves it open. One whose
/// arguments alone are open is given as the program wrote it.
///
/// The bounds of the entry are solved first, since an entry that joins a namespace has its
/// `Delegate` as a parameter that a bound settles.
fn settled_delegate<'tcx>(
    tcx: TyCtxt<'tcx>,
    lookup: ty::TraitRef<'tcx>,
    entry: DefId,
) -> Option<Ty<'tcx>> {
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let args = match_impl(&ocx, ty::Binder::dummy(lookup), entry)?;
    for clause in written_order_clauses(tcx, entry, args) {
        let clause = clause.skip_norm_wip();
        ocx.register_obligation(Obligation::new(tcx, cause.clone(), env, clause));
    }
    let item = tcx
        .associated_items(entry)
        .in_definition_order()
        .find(|item| item.name().as_str() == DELEGATE_ASSOC)?;
    let written = tcx.type_of(item.def_id).instantiate(tcx, args);
    let delegate = ocx.normalize(&cause, env, written);
    let _ = ocx.try_evaluate_obligations();
    let resolved = |ty| tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(ty));
    let delegate = resolved(delegate);
    if !delegate.has_non_region_infer() && !delegate.has_aliases() {
        return Some(delegate);
    }
    let written = resolved(written.skip_norm_wip());
    (!written.has_non_region_infer() && !matches!(written.kind(), ty::Alias(..))).then_some(written)
}
