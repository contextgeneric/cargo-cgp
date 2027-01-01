//! Why the compiler reports an overflow: a cycle in the wiring, or a lookup that grows.

use cargo_cgp_facts::CallTrait;
use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_check_anchors::check_entry_obligation;
use cargo_cgp_rustc_handle::{HasTcx, trait_name};
use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_method_traits::traits_with_method;
use cargo_cgp_rustc_walk::WalkOverflow;
use cargo_cgp_rustc_wired_types::is_context_adt;
use cargo_cgp_signals::required_trait_path;
use cargo_cgp_wiring_overflow::OverflowReason;
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt as _};
use rustc_span::Span;

/// Finding why the compiler reports an overflow on a lookup in the wiring.
#[cgp_component(OverflowExplainer)]
pub trait CanExplainOverflow {
    /// Why the lookup of the consumer obligation at `primary_span`, the overflow's caret,
    /// overflows. The obligation is a `check_components!` entry's, or else that of the
    /// consumer-method call at the caret whose consumer trait `requirement` names, as the
    /// overflow's message gives it (`Person: CanGreet`).
    ///
    /// `None` when nothing says why, which has one of these causes:
    ///
    /// - Neither gives the obligation. The span has no check entry or consumer-method call, the
    ///   call is of another trait, or the call's receiver is not read as a context without type
    ///   parameters.
    /// - The wiring of the obligation shows no reason. The overflow then follows from something
    ///   else, such as a type the compiler could not resolve.
    /// - The obligation of the check entry holds a type parameter, whose wiring is not read.
    ///
    /// Precondition: the trait solver may run, as it may not for a diagnostic of the compiler's
    /// type lowering, and the compiler has worked out the shortest paths of its types.
    fn explain_overflow(&self, primary_span: Span, requirement: &str) -> Option<OverflowReason>;
}

/// Walks the obligation for the reason, as [`walk_overflow`](WalkOverflow::walk_overflow) does.
#[cgp_impl(new WalkFromCaret)]
#[uses(HasTcx<'tcx>, WalkOverflow<'tcx>)]
impl<'tcx> OverflowExplainer {
    fn explain_overflow(&self, primary_span: Span, requirement: &str) -> Option<OverflowReason> {
        let tcx = self.tcx();
        let obligation = check_entry_obligation(tcx, primary_span)
            .or_else(|| call_obligation(tcx, primary_span, requirement))?;
        self.walk_overflow(obligation)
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
