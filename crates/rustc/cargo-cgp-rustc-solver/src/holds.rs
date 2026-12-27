//! Asking the trait solver whether a predicate already holds.

use cargo_cgp_facts::{
    HasDefIdType, HasObligationType, HoldsChecker, HoldsCheckerComponent, HoldsUnderChecker,
    HoldsUnderCheckerComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_walk::{OverflowChecker, OverflowCheckerComponent};
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{self, TyCtxt, TypingMode};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::query::evaluate_obligation::InferCtxtExt as _;
use rustc_trait_selection::traits::{EvaluationResult, ObligationCause};

use crate::unknowns::placeholders_to_infer;

/// Whether `pred` already holds: a dependency that is satisfied and so is not descended into.
pub fn holds<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyTraitClause<'tcx>) -> bool {
    holds_in(tcx, pred, ty::ParamEnv::empty())
}

/// Whether `pred` holds under the bounds that `definition` declares, those of the item around it
/// included.
pub fn holds_under<'tcx>(
    tcx: TyCtxt<'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    definition: DefId,
) -> bool {
    holds_in(tcx, pred, tcx.param_env(definition))
}

/// Whether `pred` holds under the bounds of `param_env`. Lifetimes are left out of the answer.
pub fn holds_in<'tcx>(
    tcx: TyCtxt<'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    param_env: ty::ParamEnv<'tcx>,
) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), param_env, pred);
    infcx.predicate_must_hold_modulo_regions(&obligation)
}

/// Whether the solver leaves `pred` without an answer, neither yes nor no. It does so where it
/// reaches its limit, for a type that is left open, and where a second impl may apply because a
/// name in it does not resolve.
///
/// Precondition: `pred` holds no inference variable.
pub fn overflows<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyTraitClause<'tcx>) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), ty::ParamEnv::empty(), pred);
    matches!(
        infcx.evaluate_obligation(&obligation),
        Ok(EvaluationResult::EvaluatedToAmbig | EvaluationResult::EvaluatedToAmbigStackDependent)
            | Err(_)
    )
}

/// Whether an associated-type projection already holds: used to tell a matching field type from a
/// mismatched one (`<Rectangle as HasField<Symbol!("height")>>::Value == f64` holds when `height`
/// is `f64`, fails when it is `i32`).
pub fn holds_projection<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyProjectionClause<'tcx>) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), ty::ParamEnv::empty(), pred);
    infcx.predicate_must_hold_modulo_regions(&obligation)
}

/// Whether `pred` may hold for *some* value of the call-site unknowns it carries: each
/// unknown-input placeholder becomes an inference variable, and the solver is asked whether any
/// impl could apply. It does not look at the impls when the unknown is the type that `pred` is on,
/// so the answer is `true` then, even for a trait without an impl. A leaf that fails only for the
/// placeholder but may hold for a real value states nothing the programmer can act on.
pub fn may_hold_for_some_unknown<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyTraitClause<'tcx>) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let pred = placeholders_to_infer(&infcx, pred);
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), ty::ParamEnv::empty(), pred);
    infcx.predicate_may_hold(&obligation)
}

/// Asks the trait solver in an empty environment, as [`holds`] does.
#[cgp_impl(new AskSolver)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> HoldsChecker {
    fn holds(&self, obligation: Obligation) -> bool {
        holds(self.tcx(), obligation)
    }
}

/// Asks the trait solver in the definition's environment, as [`holds_under`] does.
#[cgp_impl(new AskSolverUnder)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> HoldsUnderChecker {
    fn holds_under(&self, obligation: Obligation, definition: DefId) -> bool {
        holds_under(self.tcx(), obligation, definition)
    }
}

/// Asks the trait solver in an empty environment, as [`overflows`] does.
#[cgp_impl(new AskSolverForOverflow)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> OverflowChecker {
    fn overflows(&self, obligation: Obligation) -> bool {
        overflows(self.tcx(), obligation)
    }
}
