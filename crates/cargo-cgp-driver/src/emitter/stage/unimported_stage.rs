//! The stage for an abstract type that a definition uses without `#[use_type]`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadArgument, CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf,
    Stage, StageComponent, report_once,
};
use cargo_cgp_undeclared_requirements::UnimportedAbstractType;
use cgp::prelude::*;

use crate::detect::{ClassifyUnimportedAbstractType, DetectedUnimportedAbstractType};
use crate::emitter::{AbstractTypeUse, HasUnimportedMemory};

/// Rewords the `E0220` that an abstract type used without its `#[use_type(…)]` import produces on
/// the generated context, naming the type and carrying the import, once for each type in a
/// definition.
///
/// The stage collects the type before any diagnostic is transformed, so
/// [`UndeclaredRequirementStage`](crate::emitter::UndeclaredRequirementStage) leaves out the
/// requirement that its import satisfies, even when the requirement's `E0277` comes first.
#[cgp_impl(new UnimportedAbstractTypeStage)]
#[uses(
    HasUnimportedMemory,
    DetectUnimported<Handle>,
    CanPlanClass<UnimportedAbstractType>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasDefIdType.DefId, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        if let Some(detected) = self.detect_unimported(handle, diag) {
            self.unimported_memory().collected.push(AbstractTypeUse {
                trait_did: detected.trait_did,
                item: detected.item,
            });
        }
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let detected = self.detect_unimported(handle, diag)?;
        let used = AbstractTypeUse {
            trait_did: detected.trait_did,
            item: detected.item,
        };
        let reshape = self.reshape_of(&detected.unimported);
        let reported = &mut self.unimported_memory().reported;
        Some(report_once(reported, used, reshape))
    }
}

/// The abstract type that `diag` reports as used without its import: an `E0220` on the generated
/// context, whose type and context are read from the diagnostic's arguments, since its main message
/// is a Fluent one. [`ClassifyUnimportedAbstractType`] confirms it.
#[cgp_fn]
#[uses(CanReadDiagnostic, CanReadArgument)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasDefIdType.DefId)]
pub fn detect_unimported<Handle>(
    &self,
    handle: Option<Handle>,
    diag: &Diagnostic,
) -> Option<DetectedUnimportedAbstractType<DefId>>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyUnimportedAbstractType
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    if Self::code(diag) != Some(220) || Self::argument(diag, "assoc_kind") != Some("type") {
        return None;
    }
    let caret = Self::primary_span(diag)?;
    let type_name = Self::argument(diag, "assoc_ident")?;
    let qself = Self::argument(diag, "qself")?;
    self.fact_cx(handle?)
        .classify_unimported_abstract_type(caret, type_name, qself)
}
