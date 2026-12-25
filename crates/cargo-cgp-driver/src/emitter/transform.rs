//! The transform of one diagnostic.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{CanRunStage, HasDiagnosticType, HasReshapeType, Reshape};
use cgp::prelude::*;

use crate::emitter::buffer::BufEntry;
use crate::emitter::crate_facts::{CanDropMacroSuggestions, CanPostprocess};
use crate::emitter::diagnostic_resolver::CanResolveDiagnostic;
use crate::emitter::edit::{bound_candidate_lists, push_suggestion};
use crate::emitter::emitter_core::{EmitterCore, HasEmitterCore, HasEmitterCoreType};
use crate::emitter::fallback::transform_or_original;
use crate::emitter::pipeline::apply_reshape;
use crate::emitter::resolution::Resolution;

/// Transforming one diagnostic: the stages, then the resolver's step, then the tail that buffers
/// the result, over any context that holds the core.
#[cgp_module(CanTransform)]
#[uses(
    HasEmitterCore,
    CanPostprocess,
    CanDropMacroSuggestions,
    for<'tcx> CanRunStage<TyCtxt<'tcx>>,
    for<'tcx> CanResolveDiagnostic<TyCtxt<'tcx>>,
)]
#[use_type(
    HasEmitterCoreType.{open EmitterCore},
    HasDiagnosticType.{Diagnostic = DiagInner},
    HasSpanType.{Span = Span},
    HasReshapeType.{open Reshape},
)]
pub mod diagnostic_transform {
    use cargo_cgp_claim::Claim;
    use cargo_cgp_text_pass::Origin;
    use rustc_errors::DiagInner;
    use rustc_middle::ty::TyCtxt;
    use rustc_span::Span;

    use super::{
        BufEntry, CanDropMacroSuggestions, CanPostprocess, CanResolveDiagnostic, CanRunStage,
        EmitterCore, HasDiagnosticType, HasEmitterCore, HasEmitterCoreType, HasReshapeType,
        HasSpanType, Reshape, Resolution, apply_reshape, bound_candidate_lists, push_suggestion,
        transform_or_original,
    };

    /// Write `reshape` into `diag` and buffer the result: the tail every reshaping stage shares.
    /// The wording and the span go first, then the post-processing of a rewritten diagnostic. The
    /// core then records its spans and buffers it.
    fn reshape(&mut self, mut diag: Diagnostic, reshape: Reshape) {
        let Reshape { plan, span, fix } = reshape;
        apply_reshape(&mut diag, plan, span);
        if let Some(fix) = fix {
            push_suggestion(&mut diag, fix.message, fix.parts, fix.machine_applicable);
        }
        self.postprocess(&mut diag, Origin::Rewritten);
        self.emitter_core().finish_reshaped(diag);
    }

    /// Transform one diagnostic and buffer the result: the body of `emit_now`, which runs it
    /// contained. `original` is the diagnostic as rustc built it, kept for the flush to fall back
    /// on.
    fn transform(&mut self, diag: Diagnostic, original: &Diagnostic) {
        // The compiler handle is read once for the whole stage list. Reading it runs no query, so a
        // stage that must not query on an early-phase diagnostic still decides that itself.
        rustc_middle::ty::tls::with_opt(|tcx| self.transform_with(tcx, diag, original));
    }

    /// `transform` with the compiler handle, when one is in scope.
    fn transform_with(
        &mut self,
        tcx: Option<TyCtxt<'_>>,
        mut diag: Diagnostic,
        original: &Diagnostic,
    ) {
        // The injected `--verbose` lists every implementor in a failed bound's help; cut the list
        // back to rustc's own length before anything else reads the diagnostic.
        bound_candidate_lists(&mut diag);
        match self.run_stage(tcx, &diag) {
            None => {}
            Some(Claim::Drop) => return,
            Some(Claim::Take(reshape)) => return self.reshape(diag, reshape),
        }
        let resolution = self.resolve_diagnostic(tcx, &mut diag);
        self.finish(diag, original, resolution);
    }

    /// The final tail, after the resolver's step: post-process the result, drop the suggestions a
    /// macro made wrong, and hand it to the core, which records, de-duplicates, and buffers it.
    fn finish(&mut self, mut diag: Diagnostic, original: &Diagnostic, resolution: Resolution) {
        // Post-process the result either way, so no raw CGP construct leaks. A typed resolution
        // or a text rewrite constructs the message, so its paths render bare (`@…`); a diagnostic
        // the tool left untouched keeps the `Path!(@…)` resugaring form.
        let origin = match &resolution {
            Resolution::Drop => return,
            Resolution::Resolved(_) | Resolution::Declined { rewritten: true } => Origin::Rewritten,
            Resolution::Declined { rewritten: false } => Origin::Untransformed,
        };
        self.postprocess(&mut diag, origin);
        self.drop_macro_suggestions(&mut diag);
        self.emitter_core().finish(diag, original, resolution);
    }

    /// Transform and buffer `diag`, containing a panic in the transform: the diagnostic is then
    /// buffered as rustc built it, with a note saying why, and the compilation goes on.
    pub fn emit_now(&mut self, diag: Diagnostic) {
        let bug_report_url = self.emitter_core().bug_report_url;
        if let Some(original) = transform_or_original(diag, bug_report_url, |diag, original| {
            self.transform(diag, original);
        }) {
            self.buffer_untransformed(original);
        }
    }

    /// Buffer `diag` as it stands, without a transform.
    pub fn buffer_untransformed(&self, #[implicit] emitter_core: &EmitterCore, diag: Diagnostic) {
        emitter_core.push(BufEntry::Plain(Box::new(diag)));
    }
}
