//! Why the compiler reports an overflow: a cycle in the wiring, a lookup that grows, or an earlier
//! error.

use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_check_anchors::{check_entry_obligation, provider_entry_obligation};
use cargo_cgp_rustc_components::is_consumer_trait;
use cargo_cgp_rustc_handle::{HasTcx, trait_name, trait_ref_outside_binder};
use cargo_cgp_rustc_labels::trait_generics;
use cargo_cgp_rustc_method_calls::{MethodCall, method_calls_at};
use cargo_cgp_rustc_method_traits::traits_with_method;
use cargo_cgp_rustc_walk::WalkOverflow;
use cargo_cgp_rustc_wired_types::is_context_adt;
use cargo_cgp_signals::{required_bound, subject_and_trait};
use cargo_cgp_wiring_overflow::{OverflowExplanation, OverflowReason};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};
use rustc_span::Span;

use crate::named_obligation::{named_context, named_obligation};

/// Finding why the compiler reports an overflow on a lookup in the wiring.
#[cgp_component(OverflowExplainer)]
pub trait CanExplainOverflow {
    /// Why the lookup that the compiler gave up at `primary_span`, the overflow's caret,
    /// overflows. `requirement` is what the overflow's message names, such as `Person: CanGreet`.
    /// The first of these that gives an obligation decides:
    ///
    /// 1. the `check_components!` entry at the caret
    /// 2. the `#[check_providers]` entry at the caret that the requirement names
    /// 3. the requirement itself ([`named_obligation()`]), at any use of a trait without parameters
    /// 4. the method call at the caret, for a trait with parameters or an instance of a generic
    ///    table, when its trait and its context are those of the requirement
    ///
    /// `None` when nothing says why, which has one of these causes:
    ///
    /// - None of them gives an obligation.
    /// - The wiring of the obligation shows no reason, such as where it has a cause of its own.
    /// - The obligation of the check entry holds a type parameter, whose wiring is not read.
    ///
    /// Precondition: the trait solver may run, as it may not for a diagnostic of the compiler's
    /// type lowering, and the compiler has worked out the shortest paths of its types.
    ///
    /// Postcondition: an [endless](OverflowExplanation::Endless) lookup has a consumer trait
    /// exactly when the definition of its trait is that of one and the requirement is a bound. At a
    /// check it is the trait of the entry, whose component the message names by its key alone. At
    /// any other use it is the trait as the message has it, which can know more of its arguments.
    fn explain_overflow(
        &self,
        primary_span: Span,
        requirement: &str,
    ) -> Option<OverflowExplanation>;
}

/// Walks the obligation for the reason, as [`walk_overflow`](WalkOverflow::walk_overflow) does.
#[cgp_impl(new WalkFromCaret)]
#[uses(HasTcx<'tcx>, WalkOverflow<'tcx>)]
impl<'tcx> OverflowExplainer {
    fn explain_overflow(
        &self,
        primary_span: Span,
        requirement: &str,
    ) -> Option<OverflowExplanation> {
        let tcx = self.tcx();
        // The context of a consumer trait or a blanket trait is the type that implements it.
        let on_context = |obligation| {
            let context = trait_ref_outside_binder(tcx, obligation).self_ty();
            (obligation, context)
        };
        let checked = check_entry_obligation(tcx, primary_span);
        let (obligation, context) = checked
            .map(on_context)
            .or_else(|| provider_entry_obligation(tcx, primary_span, requirement))
            .or_else(|| named_obligation(tcx, requirement).map(on_context))
            .or_else(|| call_obligation(tcx, primary_span, requirement).map(on_context))?;
        let overflow = match self.walk_overflow(obligation, context)? {
            OverflowReason::NeverResolves(overflow) => overflow,
            OverflowReason::FollowsFromError => return Some(OverflowExplanation::FollowsFromError),
        };
        let trait_ref = trait_ref_outside_binder(tcx, obligation);
        let consumer = if !is_consumer_trait(tcx, trait_ref.def_id) {
            None
        } else if checked.is_some() {
            let arguments = trait_generics(tcx, trait_ref, 1);
            Some(format!("{}{arguments}", trait_name(tcx, trait_ref.def_id)))
        } else {
            required_bound(requirement).map(|(_, trait_ref)| trait_ref.to_owned())
        };
        Some(OverflowExplanation::Endless { overflow, consumer })
    }
}

/// The obligation of the method call at `primary_span`, when the call's trait is the one that
/// `requirement` names by its path, as the compiler prints it. Another trait can have the same name
/// and the same method. The requirement is a bound, `Context<…>: Trait<…>`, or one on an associated
/// type, `<Context<…> as Trait<…>>::Type == _`. The trait's parameters are read from the argument
/// types that the expression typer reads, and the context as [`call_context`] finds it. The first
/// call at the span that gives such an obligation decides.
fn call_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
    requirement: &str,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let (subject, trait_ref) = subject_and_trait(requirement)?;
    let trait_path = trait_ref.split('<').next()?;
    for call in method_calls_at(tcx, &[primary_span]) {
        let Some(context) = call_context(tcx, &call, subject) else {
            continue;
        };
        for (trait_did, method_did, _) in traits_with_method(tcx, call.method) {
            if trait_name(tcx, trait_did) != trait_path {
                continue;
            }
            if let Some(top) = seed_from_call(
                tcx,
                context,
                trait_did,
                method_did,
                call.args,
                CallForm::Method,
            ) {
                return Some(top);
            }
        }
    }
    None
}

/// The context that `call` is about, which the compiler prints as `subject`: the type with a table
/// that prints so, or else the type of the receiver, such as for an instance of a generic table.
/// The receiver counts only when its definition is that of `subject`, since it can also be a
/// pointer that leads to the context.
fn call_context<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &MethodCall<'tcx>,
    subject: &str,
) -> Option<Ty<'tcx>> {
    named_context(tcx, subject).or_else(|| {
        let receiver = receiver_context(tcx, call.receiver)?;
        let path = tcx.def_path_str(receiver.ty_adt_def()?.did());
        let is_subject = subject.split('<').next() == Some(path.as_str());
        (is_subject && is_context_adt(tcx, receiver) && !receiver.has_param()).then_some(receiver)
    })
}
