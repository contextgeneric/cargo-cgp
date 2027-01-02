//! Matching the header of an impl, and reading its clauses in the order that the program wrote.

use cargo_cgp_facts::{
    HasObligationType, HasTraitRefType, TraitRefReader, TraitRefReaderComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, trait_ref_outside_binder};
use cgp::prelude::*;
use rustc_infer::infer::{InferCtxt, TyCtxtInferExt};
use rustc_middle::ty::{self, GenericArgs, Ty, TyCtxt, TypeVisitableExt, TypingMode, Unnormalized};
use rustc_span::DUMMY_SP;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::written_order;

/// The arguments of the impl `impl_did` when its trait ref unifies with `obligation` in `ocx`'s
/// inference context, or `None` when it does not. The impl's parameters start as fresh variables
/// ([`fresh_impl_ref`]) and its trait ref is normalized before it is related, so two impls whose
/// trait refs differ only in a projected argument are told apart: `eq` alone would leave the
/// projection as a goal and match both. This is the impl match to use under the next solver, since
/// `SelectionContext` debug-asserts that this solver is off when it searches for candidates or
/// evaluates one. Each caller reads the matched impl's clauses its own way.
///
/// The obligation's binder is instantiated with placeholders in this inference context first. A
/// higher-ranked obligation (`Self: for<'a> CanSerializeValue<&'a Value>`, the shape a recursive
/// provider like `SerializeIterator` carries) would otherwise reach `ocx.eq` through
/// `skip_binder()` with the `'a` bound var still escaping, tripping the inference generalizer's
/// `!source_term.has_escaping_bound_vars()` assertion and panicking rustc. Placeholders (rigid,
/// universal regions) let a *nested* higher-ranked hop resolve where fresh inference vars would
/// not: a projection through the bound lifetime (`<&'a Value as IntoIterator>::Item`) normalizes
/// deterministically against a placeholder region but stalls against an unconstrained inference
/// region. The fast path makes this a no-op for a binder-free obligation. The binder is
/// entered before the impl's variables are made, so they live in the placeholders' universe.
pub fn match_impl<'tcx>(
    ocx: &ObligationCtxt<'_, 'tcx>,
    obligation: ty::PolyTraitRef<'tcx>,
    impl_did: DefId,
) -> Option<GenericArgs<'tcx>> {
    let param_env = ty::ParamEnv::empty();
    let obligation_ref = ocx.infcx.enter_forall_and_leak_universe(obligation);
    let (impl_args, impl_ref) = fresh_impl_ref(ocx.infcx, impl_did);
    let impl_ref = ocx.normalize(
        &ObligationCause::dummy(),
        param_env,
        Unnormalized::new_wip(impl_ref),
    );
    ocx.eq(
        &ObligationCause::dummy(),
        param_env,
        obligation_ref,
        impl_ref,
    )
    .ok()?;
    Some(impl_args)
}

/// Fresh variables of `infcx` for the impl `impl_did`'s parameters, and its trait ref instantiated
/// with them, unnormalized.
pub fn fresh_impl_ref<'tcx>(
    infcx: &InferCtxt<'tcx>,
    impl_did: DefId,
) -> (GenericArgs<'tcx>, ty::TraitRef<'tcx>) {
    let tcx = infcx.tcx;
    let impl_args = infcx.fresh_args_for_item(DUMMY_SP, impl_did);
    let impl_ref = tcx
        .impl_trait_ref(impl_did)
        .instantiate(tcx, impl_args)
        .skip_norm_wip();
    (impl_args, impl_ref)
}

/// Whether the impl `impl_did` takes `required` as the type argument at `index` of its trait
/// reference, its own generic parameters standing for any type. The other arguments are not
/// considered, so each position is judged on its own. An associated type counts as the type that it
/// stands for, and as any type where a parameter decides it that `required` does not settle.
pub fn impl_accepts<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: DefId,
    index: usize,
    required: Ty<'tcx>,
) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let (_, impl_ref) = fresh_impl_ref(&infcx, impl_did);
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let written = Unnormalized::new_wip(impl_ref.args.type_at(index));
    let written = ocx.normalize(&cause, env, written);
    ocx.eq(&cause, env, written, required).is_ok() && ocx.try_evaluate_obligations().no_errors()
}

/// Whether some choice of the parameters of `definition` makes `ty`, a type over them, the type
/// `required`, lifetimes apart. A parameter stands for one type in all of its places. The bounds on
/// the parameters are not considered.
///
/// Postcondition: `true` also where the solver cannot settle that, because a parameter decides an
/// associated type in `ty`, or because `required` has one that the program leaves open.
pub fn has_instance<'tcx>(
    tcx: TyCtxt<'tcx>,
    definition: DefId,
    ty: Ty<'tcx>,
    required: Ty<'tcx>,
) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let required = ocx.normalize(&cause, env, Unnormalized::new_wip(required));
    let required = tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(required));
    if required.has_aliases() || required.has_non_region_infer() {
        return true;
    }
    let args = infcx.fresh_args_for_item(DUMMY_SP, definition);
    let instance = ty::EarlyBinder::bind(tcx, ty).instantiate(tcx, args);
    let instance = ocx.normalize(&cause, env, instance);
    let instance = tcx.erase_and_anonymize_regions(instance);
    ocx.eq(&cause, env, instance, required).is_ok() && ocx.try_evaluate_obligations().no_errors()
}

/// The clauses of `impl_did` instantiated with `args`, in the order the program wrote them
/// ([`written_order`](fn@written_order)), or in the compiler's order when the instantiation does
/// not keep one clause per written clause.
pub fn written_order_clauses<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: DefId,
    args: GenericArgs<'tcx>,
) -> Vec<Unnormalized<'tcx, ty::Clause<'tcx>>> {
    let generic = tcx.clauses_of(impl_did);
    let instantiated: Vec<Unnormalized<'tcx, ty::Clause<'tcx>>> = generic
        .instantiate(tcx, args)
        .into_iter()
        .map(|(clause, _)| clause)
        .collect();
    if instantiated.len() == generic.clauses.len() {
        written_order(tcx, generic.clauses)
            .into_iter()
            .map(|index| instantiated[index])
            .collect()
    } else {
        instantiated
    }
}

/// Takes the trait reference out of the obligation's binder, as [`trait_ref_outside_binder`] does.
#[cgp_impl(new SkipObligationBinder)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
)]
impl<'tcx> TraitRefReader {
    fn trait_ref_of(&self, obligation: Obligation) -> TraitRef {
        trait_ref_outside_binder(self.tcx(), obligation)
    }
}
