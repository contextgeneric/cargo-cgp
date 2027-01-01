//! Reading the bounds of the impl that satisfies an obligation, the next step of the walk.

use cargo_cgp_facts::{HasObligationType, ImplObligationReader, ImplObligationReaderComponent};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt, TypingMode, Unnormalized};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::open_entries::{bound_delegate_beside_error, with_delegates_beside_error};
use crate::{
    match_impl, matched_impl, resolve_fixed_projections, unknowns_to_placeholders,
    written_order_clauses,
};

/// The instantiated `where`-clause trait obligations of the impl that would satisfy `obligation`
/// (its direct dependencies), or `None` when no impl matches at all (so the caller can treat the
/// obligation as a terminal leaf). The impl is the one that [`matched_impl`] chooses, whose
/// predicates are then instantiated and normalized. `Some(vec![])` means an impl matched but
/// carries no trait-clause `where` obligations.
///
/// Postcondition: where a table has an entry whose key does not resolve, a clause on the provider
/// that the table gives names the one of [`delegate_beside_error`](crate::delegate_beside_error),
/// and not an unknown. A provider that is unknown would match the delegation blanket, and the walk
/// would take that for a wiring that leads back to itself.
pub fn impl_where_obligations<'tcx>(
    tcx: TyCtxt<'tcx>,
    obligation: ty::PolyTraitClause<'tcx>,
) -> Option<Vec<ty::PolyTraitClause<'tcx>>> {
    let param_env = ty::ParamEnv::empty();
    let trait_ref = obligation.map_bound(|p| p.trait_ref);
    let impl_did = matched_impl(tcx, trait_ref)?;
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let impl_args = match_impl(&ocx, trait_ref, impl_did)?;

    // Read the clauses in written order, so the causes they lead to are reported in it.
    let raw = written_order_clauses(tcx, impl_did, impl_args);
    // Register every predicate so the solver can propagate the constraints that *do* hold onto the
    // impl's otherwise-free parameters, before any single one is read. A record deserializer's
    // `Record: HasOptionalBuilder<Builder = Builder>` clause pins the free `Builder` param to the
    // concrete builder type; without solving it first, the sibling
    // `Record::Fields: HandleMapEntry<.., Builder>` clause (the branch that leads to the real
    // cause) carries `Builder` as a stray inference var and is dropped as inference-laden below.
    for &clause in &raw {
        ocx.register_obligation(Obligation::new(
            tcx,
            ObligationCause::dummy(),
            param_env,
            clause.skip_norm_wip(),
        ));
    }
    let _ = ocx.try_evaluate_obligations();
    for clause in &raw {
        let clause = clause.skip_norm_wip();
        if let Some([delegate, provider]) = bound_delegate_beside_error(&ocx, clause) {
            let _ = ocx.eq(&ObligationCause::dummy(), param_env, delegate, provider);
        }
    }

    let clauses = raw.into_iter();
    Some(
        clauses
            .filter_map(|clause| read_where_clause(&ocx, clause))
            .collect(),
    )
}

/// One `where` clause of an impl that the walk descends into, as it reads the clause, or `None`
/// when it is not a trait clause.
///
/// The steps serve a later pipeline stage keyed on an earlier stage's output while the walk's input
/// `In` is a call-site unknown, a rigid placeholder, as in
/// `ProviderB: Handler<Ctx, Code, <ProviderA as Handler<Ctx, Code, In>>::Output>`. `ProviderA`'s
/// own `where` clause (`In: Send`) is false against the placeholder, so its impl is rejected and
/// the projection does not reduce, even when its `type Output` does not depend on `In`. In body
/// order:
///
/// - The parent's unifications, the obligation's placeholder input among them, are substituted
///   without normalizing, so the stalled projection survives as an alias; normalizing first would
///   collapse it into an opaque inference variable.
/// - [`resolve_fixed_projections`] resolves each such alias with the placeholders as deferrable
///   inference variables, so the blocking bound is ambiguous rather than false and the solver
///   commits to the sole impl and reads off its fixed output; the next stage's input is then the
///   concrete type that carries the real cause rather than an unknowable `_`.
/// - A look-up of a provider beside an entry whose key does not resolve is replaced by the
///   provider, the one of [`delegate_beside_error`](crate::delegate_beside_error), since the solver
///   would leave it open.
/// - The clause is normalized.
/// - The inference variables left after solving, a parameter the impl match left unconstrained,
///   become rigid placeholders, so the walk still descends the stage instead of hiding every cause
///   past the first; the walk's filter of its leaves keeps one that depends on the unknown from
///   being reported, as for the unknown input of a call that the walk starts from.
///
/// The recovery and the placeholder steps change nothing in a clause with neither placeholders nor
/// stray inference variables, the common concrete-input case, and the look-up step nothing in a
/// program whose keys resolve.
pub fn read_where_clause<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    clause: Unnormalized<'tcx, ty::Clause<'tcx>>,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let infcx = ocx.infcx;
    let tcx = infcx.tcx;
    let pre = resolve_fixed_projections(
        tcx,
        infcx.deeply_resolve_ignoring_regions(clause.skip_norm_wip()),
    );
    let pre = with_delegates_beside_error(ocx, pre);
    let clause: ty::Clause<'tcx> = ocx.normalize(
        &ObligationCause::dummy(),
        ty::ParamEnv::empty(),
        Unnormalized::new_wip(pre),
    );
    let clause = infcx.deeply_resolve_ignoring_regions(clause);
    let clause = if clause.has_non_region_infer() {
        unknowns_to_placeholders(tcx, clause)
    } else {
        clause
    };
    tcx.erase_and_anonymize_regions(clause).as_trait_clause()
}

/// Reads the bounds of the impl that matches, as [`impl_where_obligations`] does.
#[cgp_impl(new MatchImplHeader)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> ImplObligationReader {
    fn impl_obligations(&self, obligation: Obligation) -> Option<Vec<Obligation>> {
        impl_where_obligations(self.tcx(), obligation)
    }
}
