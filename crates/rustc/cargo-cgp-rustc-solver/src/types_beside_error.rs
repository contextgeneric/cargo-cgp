//! The associated types that the compiler leaves open beside a wiring entry with an unresolved key.
//!
//! Such an entry keeps the provider of each lookup in its table open, and with it every type that
//! goes through that provider, such as an abstract type of the context.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_rustc_handle::is_cgp_item;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeFoldable as _, TypeFolder, TypeSuperFoldable as _, TypeVisitableExt as _,
    TypingMode, Unnormalized,
};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::open_entries::missing_entry_beside_error;
use crate::{
    delegate_beside_error, match_impl, matched_impl, projected_type, unknowns_to_placeholders,
    written_order_clauses,
};

/// An associated type of a trait, `<Self as Trait<…>>::Assoc`, without an open variable.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Projection<'tcx> {
    trait_ref: ty::TraitRef<'tcx>,
    assoc: DefId,
    /// The arguments of the trait, with those of the associated type behind them.
    args: ty::GenericArgs<'tcx>,
}

/// `clause` with each associated type in it that an unresolved wiring entry keeps open replaced by
/// the type that the entries which resolve give. Every other type stays, and so does one that holds
/// a lifetime of a `for<'a>` around it.
///
/// Precondition: the variables of `clause` that the context of `ocx` has settled are replaced
/// already.
pub fn with_types_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clause: ty::Clause<'tcx>,
) -> ty::Clause<'tcx> {
    if !clause.has_aliases() {
        return clause;
    }
    let above = &[];
    clause.fold_with(&mut BesideError { ocx, above })
}

/// Register `clauses`, the bounds of an impl, in `ocx`, and solve what can be solved. Then settle
/// each variable that a bound of the form `Table: Trait<Assoc = T>` binds to a type which an
/// unresolved wiring entry keeps open. `true` when there was such a variable.
///
/// Every bound is registered before one is read, so that those which hold settle the parameters of
/// the impl that the others name.
pub fn settle_bounds<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clauses: &[Unnormalized<'tcx, ty::Clause<'tcx>>],
) -> bool {
    settle_bounds_below(ocx, clauses, &[])
}

/// [`settle_bounds`] below the types `above`.
fn settle_bounds_below<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clauses: &[Unnormalized<'tcx, ty::Clause<'tcx>>],
    above: &[Projection<'tcx>],
) -> bool {
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let clauses = clauses.iter().map(|clause| clause.skip_norm_wip());
    for clause in clauses.clone() {
        ocx.register_obligation(Obligation::new(ocx.infcx.tcx, cause.clone(), env, clause));
    }
    let _ = ocx.try_evaluate_obligations();
    let mut settled = false;
    for clause in clauses {
        if let Some([open, ty]) = bound_type_beside_error(ocx, clause, above) {
            settled |= ocx.eq(&cause, env, open, ty).is_ok();
        }
    }
    settled
}

/// The open type that `clause` binds to an associated type, `T` in `Table: Trait<Assoc = T>`, with
/// the type that [`type_beside_error`] gives for it. The impl that `#[derive_delegate]` writes
/// names a provider in this form. `None` for any other clause, and for one whose type is settled.
fn bound_type_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clause: ty::Clause<'tcx>,
    above: &[Projection<'tcx>],
) -> Option<[Ty<'tcx>; 2]> {
    let infcx = ocx.infcx;
    let clause = infcx.deeply_resolve_ignoring_regions(clause);
    let bound = clause.as_projection_clause()?.no_bound_vars()?;
    let open = bound.term.as_type().filter(|open| open.is_ty_var())?;
    let alias = bound.projection_term.expect_ty();
    let alias = Ty::new_alias(infcx.tcx, ty::IsRigid::No, alias);
    let ty = alias.fold_with(&mut BesideError { ocx, above });
    (ty != alias).then_some([open, ty])
}

/// Replaces each associated type by what [`type_beside_error`] gives for it, below the types
/// `above`.
struct BesideError<'a, 'b, 'tcx> {
    ocx: &'a ObligationCtxt<'b, 'tcx>,
    above: &'a [Projection<'tcx>],
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for BesideError<'_, '_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.ocx.infcx.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if !ty.has_aliases() {
            return ty;
        }
        // An argument can be an associated type itself, such as the key of a look-up, so the
        // arguments are folded first.
        let ty = ty.super_fold_with(self);
        type_beside_error(self.ocx, ty, self.above).unwrap_or(ty)
    }
}

/// The type that the associated type `ty` stands for, where an unresolved wiring entry keeps it
/// open and the entries that resolve settle it. It is the error type where only the unresolved
/// entry could settle it. `None` for any other type.
///
/// A look-up of a provider, `<Table as DelegateComponent<Key>>::Delegate`, is the one that such an
/// entry keeps open itself, which [`delegate_beside_error`] answers. One in another table that has
/// no entry for the key is the error type too, where the program has an unresolved entry. Any other
/// associated type is read off the impl that gives it, when that leads to such a look-up. A type
/// that is below itself, one of `above`, stays open.
fn type_beside_error<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    ty: Ty<'tcx>,
    above: &[Projection<'tcx>],
) -> Option<Ty<'tcx>> {
    let tcx = ocx.infcx.tcx;
    let asked = closed_projection(ocx, ty)?;
    // What depends on a type with an error has that error too, which the solver would leave open.
    if let Err(reported) = asked.args.non_region_error_reported() {
        return Some(Ty::new_error(tcx, reported));
    }
    if above.contains(&asked) || !tcx.recursion_limit().value_within_limit(above.len()) {
        return None;
    }
    let above = &[above, &[asked]].concat();
    if is_cgp_item(
        tcx,
        asked.trait_ref.def_id,
        DELEGATE_COMPONENT_TRAIT,
        CGP_COMPONENT_CRATE,
    ) {
        let Some(provider) = delegate_beside_error(tcx, asked.trait_ref) else {
            let missing = missing_entry_beside_error(tcx, asked.trait_ref);
            return missing.map(|reported| Ty::new_error(tcx, reported));
        };
        // The provider can have an associated type among its arguments, such as the type of a
        // `UseType`.
        return Some(provider.fold_with(&mut BesideError { ocx, above }));
    }
    let alias = Ty::new_projection_from_args(tcx, ty::IsRigid::No, asked.assoc, asked.args);
    if projected_type(tcx, alias).is_some() {
        return None;
    }
    type_of_impl_beside_error(tcx, asked, above)
}

/// The associated type `ty` with its arguments normalized, and with a placeholder for each variable
/// of `ocx` that is open, since a question about it is asked in an inference context of its own.
/// `None` when `ty` is no associated type, or holds a lifetime of a `for<'a>` around it.
///
/// An argument that is not normalized, as the key of a component with parameters is an associated
/// type, would fit the header of every impl.
fn closed_projection<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    ty: Ty<'tcx>,
) -> Option<Projection<'tcx>> {
    let tcx = ocx.infcx.tcx;
    let ty::Alias(_, alias) = ty.kind() else {
        return None;
    };
    let ty::AliasTyKind::Projection { def_id } = alias.kind else {
        return None;
    };
    if ty.has_escaping_bound_vars() {
        return None;
    }
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let args = ocx.normalize(&cause, env, Unnormalized::new_wip(alias.args));
    let args = ocx.infcx.deeply_resolve_ignoring_regions(args);
    let args = unknowns_to_placeholders(tcx, tcx.erase_and_anonymize_regions(args));
    Some(Projection {
        trait_ref: ty::TraitRef::from_assoc(tcx, tcx.parent(def_id), args),
        assoc: def_id,
        args,
    })
}

/// The type that the impl for `asked` gives it, when an unresolved wiring entry below keeps it open
/// and it is settled without that entry. `above` are the types on the way to it, `asked` included.
fn type_of_impl_beside_error<'tcx>(
    tcx: TyCtxt<'tcx>,
    asked: Projection<'tcx>,
    above: &[Projection<'tcx>],
) -> Option<Ty<'tcx>> {
    let trait_ref = ty::Binder::dummy(asked.trait_ref);
    let impl_did = matched_impl(tcx, trait_ref)?;
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let impl_args = match_impl(&ocx, trait_ref, impl_did)?;
    let clauses = written_order_clauses(tcx, impl_did, impl_args);
    let bound = settle_bounds_below(&ocx, &clauses, above);

    let item = tcx
        .associated_items(impl_did)
        .in_definition_order()
        .find(|item| item.trait_item_def_id() == Some(asked.assoc))?;
    let args = asked
        .args
        .rebase_onto(tcx, asked.trait_ref.def_id, impl_args);
    let written = tcx
        .type_of(item.def_id)
        .instantiate(tcx, args)
        .skip_norm_wip();
    let written = infcx.deeply_resolve_ignoring_regions(written);
    let given = written.fold_with(&mut BesideError { ocx: &ocx, above });
    if !bound && given == written {
        return None;
    }
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let given = ocx.normalize(&cause, env, Unnormalized::new_wip(given));
    let _ = ocx.try_evaluate_obligations();
    let given = tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(given));
    (!given.has_non_region_infer() && !given.has_aliases()).then_some(given)
}
