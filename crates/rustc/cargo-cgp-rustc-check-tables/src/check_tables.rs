//! Reading from the compiler what the decisions on a check table ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_check_tables::{
    CheckForm, CheckImpl, CheckImplFinder, CheckImplFinderComponent, CheckImplReader,
    CheckImplReaderComponent, CheckMacroReader, CheckMacroReaderComponent, HasCheckImplType,
    ParameterizedComponentRecognizer, ParameterizedComponentRecognizerComponent,
    PassingParamsLister, PassingParamsListerComponent, RepeatedWiringRecognizer,
    RepeatedWiringRecognizerComponent, UnitParamsRecognizer, UnitParamsRecognizerComponent,
    WiredCheckRecognizer, WiredCheckRecognizerComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CHECK_COMPONENTS_MACRO, DELEGATE_AND_CHECK_COMPONENTS_MACRO,
    DELEGATE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT,
};
use cargo_cgp_macro_names::invokes_macro;
use cargo_cgp_rustc_check_impls::{
    can_use_component_supertrait, check_impls_at, impl_self_ty_span, provider_check_supertrait,
};
use cargo_cgp_rustc_components::{marker_provider_trait, marker_to_consumer};
use cargo_cgp_rustc_handle::{
    HasTcx, RustcFactTypes, byte_range, find_cgp_trait, is_cgp_item, trait_ref_outside_binder,
};
use cargo_cgp_rustc_macro_impls::is_from_macro_of_cgp;
use cargo_cgp_rustc_solver::fresh_impl_ref;
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::def_id::DefId;
use rustc_span::hygiene::{ExpnKind, MacroKind};
use rustc_span::{DUMMY_SP, Span};
use rustc_trait_selection::traits::query::evaluate_obligation::InferCtxtExt as _;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// Finds each impl by the span of its `Self` type, as [`check_impls_at`] does.
#[cgp_impl(new FindCheckImplBySelfTy)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasSpanType.{Span = Span},
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCheckImplType.{open CheckImpl},
)]
impl<'tcx> CheckImplFinder {
    fn check_impls_at(&self, span: Span) -> Vec<CheckImpl> {
        let tcx = self.tcx();
        check_impls_at(tcx, span, can_use_component_supertrait)
            .filter_map(|check| read_check(tcx, check.impl_did, check.asserted))
            .collect()
    }
}

/// Reads the check off the supertrait of the impl's trait that [`can_use_component_supertrait`] or
/// [`provider_check_supertrait`] finds.
#[cgp_impl(new ReadCheckSupertrait)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCheckImplType.{open CheckImpl},
)]
impl<'tcx> CheckImplReader {
    fn check_impl_of(&self, impl_did: DefId) -> Option<CheckImpl> {
        let tcx = self.tcx();
        let trait_ref = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        let supertrait = can_use_component_supertrait(tcx, trait_ref.def_id)
            .or_else(|| provider_check_supertrait(tcx, trait_ref.def_id))?;
        let asserted = supertrait.instantiate_supertrait(tcx, ty::Binder::dummy(trait_ref));
        read_check(tcx, impl_did, asserted)
    }
}

/// The check of the impl `impl_did`, whose trait has the supertrait `asserted`,
/// `Context: CanUseComponent<Component, Params>` or
/// `Provider: IsProviderFor<Component, Context, Params>`.
fn read_check<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: DefId,
    asserted: ty::Clause<'tcx>,
) -> Option<CheckImpl<RustcFactTypes<'tcx>>> {
    let asserted = asserted.as_trait_clause()?.skip_binder().trait_ref;
    let args = asserted.args;
    let (provider, context, params) = if is_cgp_item(
        tcx,
        asserted.def_id,
        IS_PROVIDER_FOR_TRAIT,
        CGP_COMPONENT_CRATE,
    ) {
        (Some(args.type_at(0)), args.type_at(2), args.type_at(3))
    } else {
        (None, args.type_at(0), args.type_at(2))
    };
    let trait_ref = |did| {
        tcx.impl_trait_ref(did)
            .instantiate_identity()
            .skip_norm_wip()
    };
    let checked = trait_ref(impl_did);
    // A repeated entry gives an equal impl, whose parameters have the same names and places. Each
    // check of a provider has its place in the attribute, so another place is a repeated provider.
    // The bytes are compared, since an incremental compilation marks a span with its item.
    let place = |did| impl_self_ty_span(tcx, did).map(byte_range);
    let repeats = tcx.all_impls(checked.def_id).filter(|&other| {
        trait_ref(other) == checked
            && table_macro_of(tcx, other).is_some()
            && (provider.is_none() || place(other) == place(impl_did))
    });
    Some(CheckImpl::<RustcFactTypes<'tcx>> {
        impl_did,
        check_trait: checked.def_id,
        context,
        provider,
        component: args.type_at(1),
        params: (!params.is_unit()).then_some(params),
        form: table_macro_of(tcx, impl_did),
        times: repeats.count(),
    })
}

/// The check macro of CGP's that wrote the impl `impl_did`, known by the macro's definition.
fn table_macro_of(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<CheckForm> {
    let span = tcx.def_span(impl_did);
    let from = |macro_name| is_from_macro_of_cgp(tcx, span, |name| name == macro_name);
    if from(DELEGATE_AND_CHECK_COMPONENTS_MACRO) {
        Some(CheckForm::DelegateAndCheckComponents)
    } else if from(CHECK_COMPONENTS_MACRO) {
        Some(CheckForm::CheckComponents)
    } else {
        None
    }
}

/// Unifies the check with the key and the context of each entry.
#[cgp_impl(new CountEntriesOfCheck)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> RepeatedWiringRecognizer {
    fn is_wired_twice(&self, impl_did: DefId) -> bool {
        is_wired_twice(self.tcx(), impl_did)
    }
}

/// Whether two `DelegateComponent` impls of the crate at least fit the component and the context of
/// the check impl `check_did`, with the parameters of all three open. One whose key is a bare
/// parameter is passed over.
fn is_wired_twice(tcx: TyCtxt<'_>, check_did: DefId) -> bool {
    let Some(supertrait) = can_use_component_supertrait(tcx, tcx.impl_trait_id(check_did)) else {
        return false;
    };
    let Some(delegate_component) =
        find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE)
    else {
        return false;
    };
    let cause = ObligationCause::dummy();
    let wires_check = |entry_did: DefId| {
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        let ocx = ObligationCtxt::new(&infcx);
        let (_, check_ref) = fresh_impl_ref(&infcx, check_did);
        let asserted = supertrait.instantiate_supertrait(tcx, ty::Binder::dummy(check_ref));
        let Some(can_use) = asserted.as_trait_clause() else {
            return false;
        };
        let can_use = trait_ref_outside_binder(tcx, can_use);
        // `DelegateComponent<Key>`, with args `[Table, Key]`.
        let (_, entry_ref) = fresh_impl_ref(&infcx, entry_did);
        let param_env = ty::ParamEnv::empty();
        !entry_ref.args.type_at(1).is_ty_var()
            && ocx
                .eq(&cause, param_env, entry_ref.self_ty(), can_use.self_ty())
                .is_ok()
            && ocx
                .eq(
                    &cause,
                    param_env,
                    entry_ref.args.type_at(1),
                    can_use.args.type_at(1),
                )
                .is_ok()
    };
    let entries = tcx
        .all_impls(delegate_component)
        .filter(|entry_did| entry_did.is_local() && wires_check(*entry_did));
    entries.take(2).count() == 2
}

/// Counts the generics of the consumer trait, whose first is the context.
#[cgp_impl(new CountConsumerGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ParameterizedComponentRecognizer {
    fn takes_params(&self, key: Ty) -> bool {
        let tcx = self.tcx();
        marker_to_consumer(tcx, key)
            .is_some_and(|(consumer_did, _)| tcx.generics_of(consumer_did).own_params.len() > 1)
    }
}

/// Reads the supertrait of the component's provider trait.
#[cgp_impl(new UnifyUnitWithParams)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> UnitParamsRecognizer {
    fn accepts_unit_params(&self, key: Ty) -> bool {
        accepts_unit_params(self.tcx(), key)
    }
}

/// Whether `()` unifies with the `Params` of `IsProviderFor<Key, Context, Params>`, the supertrait
/// that the component's macro gives the provider trait, where its key is `key`. A component that
/// the program wrote without that supertrait counts as one that `()` can serve.
fn accepts_unit_params<'tcx>(tcx: TyCtxt<'tcx>, key: Ty<'tcx>) -> bool {
    let Some(provider_did) = marker_provider_trait(tcx, key) else {
        return true;
    };
    let supertraits = tcx.explicit_super_clauses_of(provider_did).skip_binder();
    let provider_for = supertraits.iter().find_map(|&(clause, _)| {
        let bound = trait_ref_outside_binder(tcx, clause.as_trait_clause()?);
        is_cgp_item(
            tcx,
            bound.def_id,
            IS_PROVIDER_FOR_TRAIT,
            CGP_COMPONENT_CRATE,
        )
        .then_some(bound)
    });
    let Some(provider_for) = provider_for else {
        return true;
    };
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let fresh = infcx.fresh_args_for_item(DUMMY_SP, provider_did);
    let args = ty::EarlyBinder::bind(tcx, provider_for.args)
        .instantiate(tcx, fresh)
        .skip_norm_wip();
    let cause = ObligationCause::dummy();
    let param_env = ty::ParamEnv::empty();
    // `IsProviderFor<Key, Context, Params>`, with args `[Provider, Key, Context, Params]`.
    ocx.eq(&cause, param_env, args.type_at(1), key).is_ok()
        && ocx
            .eq(&cause, param_env, args.type_at(3), tcx.types.unit)
            .is_ok()
}

/// Asks the solver for the lookup of the check's component in the wiring of its context.
#[cgp_impl(new AskSolverForEntry)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCheckImplType.{open CheckImpl},
)]
impl<'tcx> WiredCheckRecognizer {
    fn is_wired(&self, check: &CheckImpl) -> bool {
        let tcx = self.tcx();
        find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE).is_some_and(|lookup| {
            let args = [check.context, check.component];
            holds_in_check(tcx, check.impl_did, ty::TraitRef::new(tcx, lookup, args))
        })
    }
}

/// Whether `required` holds under the bounds that the check impl `check_did` declares, lifetimes
/// apart.
fn holds_in_check<'tcx>(tcx: TyCtxt<'tcx>, check_did: DefId, required: ty::TraitRef<'tcx>) -> bool {
    let param_env = tcx.param_env(check_did);
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), param_env, required);
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    infcx.predicate_must_hold_modulo_regions(&obligation)
}

/// Matches the check against each provider's impl, and asks the solver.
#[cgp_impl(new MatchProviderImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCheckImplType.{open CheckImpl},
)]
impl<'tcx> PassingParamsLister {
    fn passing_params(&self, check: &CheckImpl) -> Vec<Ty> {
        passing_params(self.tcx(), check)
    }
}

/// The `Params` of each `IsProviderFor` impl whose component and context unify with the check's,
/// kept only when `Context: CanUseComponent<Marker, Params>` holds in the check impl's environment.
/// An impl offers none when the two leave a part of its `Params` open, as a provider generic over
/// every parameter does unless the key holds the parameter. An impl for the unit parameters offers
/// none. There are none at all for an impl whose trait is no check
/// trait, and in a program without `IsProviderFor`.
fn passing_params<'tcx>(
    tcx: TyCtxt<'tcx>,
    check: &CheckImpl<RustcFactTypes<'tcx>>,
) -> Vec<Ty<'tcx>> {
    let check_trait = tcx.impl_trait_id(check.impl_did);
    let Some(can_use) =
        can_use_component_supertrait(tcx, check_trait).and_then(|clause| clause.as_trait_clause())
    else {
        return Vec::new();
    };
    let Some(is_provider_for) = find_cgp_trait(tcx, IS_PROVIDER_FOR_TRAIT, CGP_COMPONENT_CRATE)
    else {
        return Vec::new();
    };
    let param_env = tcx.param_env(check.impl_did);
    let cause = ObligationCause::dummy();
    let mut passing = Vec::new();
    for impl_did in tcx.all_impls(is_provider_for) {
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        let ocx = ObligationCtxt::new(&infcx);
        let (_, impl_ref) = fresh_impl_ref(&infcx, impl_did);
        // `IsProviderFor<Component, Context, Params>`, with args `[Provider, Component, Context,
        // Params]`.
        if ocx
            .eq(&cause, param_env, impl_ref.args.type_at(1), check.component)
            .is_err()
            || ocx
                .eq(&cause, param_env, impl_ref.args.type_at(2), check.context)
                .is_err()
        {
            continue;
        }
        let params = infcx.deeply_resolve_ignoring_regions(impl_ref.args.type_at(3));
        if params.has_infer() || params.is_unit() {
            continue;
        }
        let at_params = ty::TraitRef::new(
            tcx,
            can_use.def_id(),
            [check.context, check.component, params],
        );
        if holds_in_check(tcx, check.impl_did, at_params) {
            passing.push(params);
        }
    }
    passing
}

/// Reads the macro from the expansion that the span holds, as [`check_macro_at`] does.
#[cgp_impl(new ReadCheckMacroOfExpansion)]
#[use_type(HasSpanType.{Span = Span})]
impl CheckMacroReader {
    fn check_macro_at(&self, span: Span) -> Option<CheckForm> {
        check_macro_at(span)
    }
}

/// The check macro whose expansion `span` comes from, or `None` for a span no check macro wrote.
/// `delegate_and_check_components!` is looked for first, in case its expansion passes through
/// `check_components!`. The test reads the span's expansion data alone: an `E0428` comes from name
/// resolution, before any query that reads the HIR or the crate list is safe to run.
pub fn check_macro_at(span: Span) -> Option<CheckForm> {
    let from = |macro_name: &str| {
        span.macro_backtrace().any(|expansion| {
            matches!(expansion.kind, ExpnKind::Macro(MacroKind::Bang, name)
                if invokes_macro(name.as_str(), macro_name))
        })
    };
    if from(DELEGATE_AND_CHECK_COMPONENTS_MACRO) {
        Some(CheckForm::DelegateAndCheckComponents)
    } else if from(CHECK_COMPONENTS_MACRO) {
        Some(CheckForm::CheckComponents)
    } else {
        None
    }
}
