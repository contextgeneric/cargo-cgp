//! The provider of a lookup that an entry with an unresolved key keeps open.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_ASSOC, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_rustc_handle::is_cgp_item;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeFoldable as _, TypeFolder, TypeSuperFoldable as _, TypeVisitableExt as _,
    TypingMode, Unnormalized,
};
use rustc_span::ErrorGuaranteed;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::{
    header_unifies, match_impl, most_special_impl, unknowns_to_placeholders, written_order_clauses,
};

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
/// lookup. Otherwise the type holds no inference variable, and no associated type that the program
/// leaves open.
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

/// The error that the compiler reported for a type in the header of the impl `entry`, or `None`
/// when every type there resolves. An error on a lifetime leaves the types as they are.
fn header_error(tcx: TyCtxt<'_>, entry: DefId) -> Option<ErrorGuaranteed> {
    let header = tcx.impl_trait_ref(entry).skip_binder();
    header.non_region_error_reported().err()
}

/// The `Delegate` of `entry` for `lookup`, or `None` while the program leaves it open.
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
    let delegate = tcx.type_of(item.def_id).instantiate(tcx, args);
    let delegate = ocx.normalize(&cause, env, delegate);
    let _ = ocx.try_evaluate_obligations();
    let delegate = infcx.deeply_resolve_ignoring_regions(delegate);
    let delegate = tcx.erase_and_anonymize_regions(delegate);
    (!delegate.has_non_region_infer() && !delegate.has_aliases()).then_some(delegate)
}

/// `clause` with each look-up of a provider in it, a `<Table as DelegateComponent<Key>>::Delegate`,
/// replaced by what [`delegate_beside_error`] gives for it. The delegation blanket and the impl for
/// `RedirectLookup` name the provider in this form. A look-up beside no unresolved entry stays, and
/// so does one that holds a lifetime of a `for<'a>` around it.
///
/// Precondition: the variables of `clause` that the context of `ocx` has settled are replaced
/// already.
pub fn with_delegates_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clause: ty::Clause<'tcx>,
) -> ty::Clause<'tcx> {
    if !clause.has_aliases() {
        return clause;
    }
    clause.fold_with(&mut DelegateFolder { ocx })
}

/// Replaces each look-up of a provider, for [`with_delegates_beside_error`].
struct DelegateFolder<'a, 'b, 'tcx> {
    ocx: &'a ObligationCtxt<'b, 'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for DelegateFolder<'_, '_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.ocx.infcx.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if !ty.has_aliases() {
            return ty;
        }
        // The key can be a look-up itself, so it is folded first.
        let ty = ty.super_fold_with(self);
        if let ty::Alias(_, alias) = ty.kind()
            && matches!(alias.kind, ty::AliasTyKind::Projection { .. })
            && let Some(provider) = provider_beside_error(self.ocx, alias.trait_ref(self.cx()))
        {
            return provider;
        }
        ty
    }
}

/// The open type that `clause` binds to the provider of a look-up, `D` in
/// `Table: DelegateComponent<Key, Delegate = D>`, with the provider that [`delegate_beside_error`]
/// gives for the look-up. The impl that `#[derive_delegate]` writes names the provider in this
/// form. `None` for any other clause, for one whose type is settled, and for a look-up
/// beside no unresolved entry.
pub fn bound_delegate_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clause: ty::Clause<'tcx>,
) -> Option<[Ty<'tcx>; 2]> {
    let infcx = ocx.infcx;
    let clause = infcx.deeply_resolve_ignoring_regions(clause);
    let bound = clause.as_projection_clause()?.no_bound_vars()?;
    let delegate = bound
        .term
        .as_type()
        .filter(|delegate| delegate.is_ty_var())?;
    let provider = provider_beside_error(ocx, bound.projection_term.trait_ref(infcx.tcx))?;
    Some([delegate, provider])
}

/// What [`delegate_beside_error`] gives for `lookup`, or `None` when it is a bound on another trait
/// than `DelegateComponent`, or holds a lifetime of a `for<'a>` around it.
///
/// The key is normalized first, since that of a component with parameters is an associated type,
/// which would fit every entry. The variables that are left open become placeholders, since the
/// question is asked in an inference context of its own.
fn provider_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    lookup: ty::TraitRef<'tcx>,
) -> Option<Ty<'tcx>> {
    let tcx = ocx.infcx.tcx;
    let is_lookup = is_cgp_item(
        tcx,
        lookup.def_id,
        DELEGATE_COMPONENT_TRAIT,
        CGP_COMPONENT_CRATE,
    );
    if !is_lookup || lookup.has_escaping_bound_vars() {
        return None;
    }
    let lookup = ocx.normalize(
        &ObligationCause::dummy(),
        ty::ParamEnv::empty(),
        Unnormalized::new_wip(lookup),
    );
    let lookup = ocx.infcx.deeply_resolve_ignoring_regions(lookup);
    let lookup = tcx.erase_and_anonymize_regions(lookup);
    delegate_beside_error(tcx, unknowns_to_placeholders(tcx, lookup))
}
