//! The stage for a getter's owned return that is not `Copy`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_getters::{GetterReturnsNonCopy, is_copy_bound_text};
use cargo_cgp_plan::CanPlanClass;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage, StageComponent,
};

/// Rewords the `E0277` of a getter macro's `copy_value` call on a getter's owned return. The
/// return's type is not `Copy`. rustc names only the type, at the attribute, with a note on
/// `copy_value`'s bound. The reshape `[CGP-E071]` names the getter and keeps the caret. Gated to
/// an unmet `Copy` bound's message, so the detector walks the crate's bodies only for one.
/// [`detect::detect_getter_returns_non_copy`] confirms it structurally.
#[cgp_impl(new GetterReturnsNonCopyStage)]
#[uses(CanReadDiagnostic, CanPlanClass<GetterReturnsNonCopy>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_copy_bound_text)
        {
            return None;
        }
        let mistake = detect::detect_getter_returns_non_copy(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&mistake)))
    }
}
