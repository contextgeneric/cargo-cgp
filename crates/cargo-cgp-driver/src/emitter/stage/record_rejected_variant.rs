//! The stage that records a `#[derive(CgpData)]`'s rejection of a variant.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rejected_derives::is_rejected_variant_text;
use cgp::prelude::*;
use rustc_span::Span;

use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};

/// The primary spans of the variants that `#[derive(CgpData)]` rejected this compilation, so a
/// later failure that only restates the derive's error is dropped
/// ([`restates_rejected_derive`](super::restates_rejected_derive)).
#[cgp_auto_getter]
pub trait HasRejectedVariantSpans {
    /// The spans, in the order recorded.
    fn rejected_variant_spans(&mut self) -> &mut Vec<Span>;
}

/// Records the caret of a derive's error, and leaves every diagnostic to the next stage, so the
/// error is shown as rustc wrote it. A derive's error arrives during expansion, before any failure
/// it causes.
#[cgp_impl(new RecordRejectedVariant)]
#[uses(HasRejectedVariantSpans, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag).is_none()
            && Self::main_message(diag).is_some_and(is_rejected_variant_text)
        {
            self.rejected_variant_spans()
                .extend(Self::primary_span(diag));
        }
        None
    }
}
