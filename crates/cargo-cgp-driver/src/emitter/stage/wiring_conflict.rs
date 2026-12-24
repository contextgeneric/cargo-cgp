//! The stage for a duplicate-key wiring conflict.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_item_names::{DELEGATE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_wiring_conflicts::WiringConflict;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect::{self, ConflictTrait};
use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage,
    StageComponent,
};

/// Handles the `E0119` a duplicate `delegate_components!` or `cgp_namespace!` entry produces as one
/// logical error. The redundant `IsProviderFor` half of the pair is dropped, and the
/// `DelegateComponent` half is reworded to name the colliding keys, keeping rustc's two carets. The
/// message text routes the shape, and the typed classifier verifies that genuine CGP impls sit at
/// the caret before either fires.
#[cgp_impl(new WiringConflictStage)]
#[uses(CanReadDiagnostic, CanReadSpans, CanPlanClass<WiringConflict>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let (tcx, message, primary_span) =
            (tcx?, Self::main_message(diag)?, Self::primary_span(diag)?);
        // `IsProviderFor` is checked first: a `DelegateComponent` conflict names only
        // `DelegateComponent`, while its companion names `IsProviderFor`. A message naming neither
        // can still be a `cgp_namespace!` conflict on the user's own namespace trait, which the
        // classifier recognizes by the impls at the carets.
        let variant = if message.contains(IS_PROVIDER_FOR_TRAIT) {
            ConflictTrait::IsProviderFor
        } else if message.contains(DELEGATE_COMPONENT_TRAIT) {
            ConflictTrait::Delegate
        } else {
            ConflictTrait::Other
        };
        let claim = detect::classify_wiring_conflict(
            tcx,
            variant,
            primary_span,
            &Self::labelled_spans(diag),
        )?;
        Some(claim.map(|conflict| self.reshape_of(&conflict)))
    }
}
