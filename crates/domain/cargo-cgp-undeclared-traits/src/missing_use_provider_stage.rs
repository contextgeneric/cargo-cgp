//! The stage for an inner provider that a CGP body calls without `#[use_provider]`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::is_unbounded_type_param_item_text;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyMissingUseProvider, MissingUseProvider};

/// Rewords the `E0599` a higher-order provider produces when it calls an inner provider it never
/// imported with `#[use_provider]`, which leaks `__Context__` and suggests the wrong
/// (consumer-trait) bound. Gated to the "no associated item for a type parameter" shape, reported
/// during the calling body's typeck, where the queries of the facts are cached (unlike the
/// resolution-class `E0599` emitted mid-`clauses_of`); its main message is a Fluent one, so its
/// help is read. [`ClassifyMissingUseProvider`] confirms it structurally.
#[cgp_impl(new MissingUseProviderStage)]
#[uses(
    CanReadDiagnostic,
    CanSearchMessages,
    CanHelpClass<MissingUseProvider>,
    CanPlanClass<MissingUseProvider>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyMissingUseProvider + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599)
            || !Self::has_text(diag, &is_unbounded_type_param_item_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let missing = self.fact_cx(handle?).classify_missing_use_provider(caret)?;
        Some(Claim::Take(self.reshape_class(&missing)))
    }
}
