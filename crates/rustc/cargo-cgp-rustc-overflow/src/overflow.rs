//! How a wiring overflow never resolves: a cycle in the wiring, or a lookup that grows.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::CallTrait;
use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_check_anchors::check_entry_obligation;
use cargo_cgp_rustc_handle::{HasTcx, trait_name};
use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_method_traits::traits_with_method;
use cargo_cgp_rustc_walk::WalkOverflow;
use cargo_cgp_rustc_wired_types::is_context_adt;
use cargo_cgp_signals::required_trait_path;
use cargo_cgp_wiring_overflow::WiringOverflow;
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt as _};
use rustc_span::Span;

/// Finding why a lookup in the wiring never resolves.
#[cgp_component(OverflowExplainer)]
pub trait CanExplainOverflow {
    /// How the lookup of the consumer obligation at `primary_span`, the overflow's caret, never
    /// resolves. The obligation is a `check_components!` entry's, or else that of the
    /// consumer-method call at the caret whose consumer trait `requirement` names, as the
    /// overflow's message gives it (`Person: CanGreet`).
    ///
    /// - `None`: neither gives the obligation, so nothing says why the lookup overflowed. The span
    ///   has no check entry or consumer-method call, the call is of another trait, or the call's
    ///   receiver is not read as a context without type parameters.
    /// - `Claim::Drop`: the wiring of the obligation shows no reason. The overflow then follows
    ///   from something else, such as a type the compiler could not resolve, or the obligation of
    ///   the check entry holds a type parameter, whose wiring is not read.
    /// - `Claim::Take`: the lookup meets an obligation again, or grows, as the reason says.
    ///
    /// Precondition: the trait solver may run, as it may not for a diagnostic of the compiler's
    /// type lowering, and the compiler has worked out the shortest paths of its types.
    fn explain_overflow(
        &self,
        primary_span: Span,
        requirement: &str,
    ) -> Option<Claim<WiringOverflow>>;
}

/// Walks the obligation, as [`walk_overflow`](WalkOverflow::walk_overflow) does: the guard that
/// cuts the walk is the reason.
#[cgp_impl(new WalkFromCaret)]
#[uses(HasTcx<'tcx>, WalkOverflow<'tcx>)]
impl<'tcx> OverflowExplainer {
    fn explain_overflow(
        &self,
        primary_span: Span,
        requirement: &str,
    ) -> Option<Claim<WiringOverflow>> {
        let tcx = self.tcx();
        let obligation = check_entry_obligation(tcx, primary_span)
            .or_else(|| call_obligation(tcx, primary_span, requirement))?;
        Some(
            self.walk_overflow(obligation)
                .map_or(Claim::Drop, Claim::Take),
        )
    }
}

/// The consumer obligation of the method call at `primary_span`, when the call's consumer trait is
/// the one `requirement` (`Context: Trait<…>`) names by its path, as the compiler prints it.
/// Another trait can have the same name and the same method. The context is read off the receiver,
/// and the consumer's parameters from the argument types the expression typer reads. The first call
/// at the span that gives such an obligation decides.
fn call_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
    requirement: &str,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let path = required_trait_path(requirement)?;
    for call in method_calls_at(tcx, &[primary_span]) {
        let Some(context) = receiver_context(tcx, call.receiver) else {
            continue;
        };
        if !is_context_adt(tcx, context) || context.has_param() {
            continue;
        }
        for (trait_did, method_did, kind) in traits_with_method(tcx, call.method) {
            if kind != CallTrait::Consumer || trait_name(tcx, trait_did) != path {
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
