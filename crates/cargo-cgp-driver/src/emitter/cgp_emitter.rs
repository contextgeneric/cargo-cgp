//! The wrapping [`Emitter`] that transforms CGP diagnostics before delegating.

use std::path::Path;
use std::sync::{Arc, Mutex, TryLockError};

use cargo_cgp_error_processing::order::Spanless;
use cargo_cgp_error_processing::rewrite::ComponentNameMap;
use cargo_cgp_error_processing::{CheckMistake, EntryMistake, Origin};
use cgp::prelude::*;
use rustc_data_structures::marker::DynSend;
use rustc_errors::DiagInner;
use rustc_errors::emitter::{Emitter, TimingEvent};
use rustc_errors::timings::TimingRecord;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::component_map::build_name_map_from_tls;
use crate::emitter::buffer::{BufEntry, settle_pending};
use crate::emitter::check_entry::{CanPreferCheckEntry, CheckEntryLookup};
use crate::emitter::containment::contain;
use crate::emitter::crate_facts::{
    CanDropMacroSuggestions, CanPostprocess, EMPTY_AMBIGUOUS_NAMES, KnowsCrateFacts,
};
use crate::emitter::deferred::{
    DeferredTarget, SharedTarget, defer, is_deferring, register_target, take_queued,
};
use crate::emitter::diagnostic_resolver::CanResolveDiagnostic;
use crate::emitter::edit::{bound_candidate_lists, push_suggestion};
use crate::emitter::emitter_core::{
    EmitterCore, HasEmitterCore, HasEmitterCoreType, HasEmitterType,
};
use crate::emitter::fallback::{render_or_untransformed, transform_or_original};
use crate::emitter::flush::render;
use crate::emitter::order::sort_canonically;
use crate::emitter::output::{Output, lock_output, register_output};
use crate::emitter::pipeline::{
    BufferEditor, BufferEditorComponent, CanRunStage, HasDiagnosticType, HasReshapeType,
    HasSpanType, Reshape, UnprovableRequirementReader, UnprovableRequirementReaderComponent,
    apply_reshape,
};
use crate::emitter::stage::{CgpImplMisuses, Resolution, UnimportedMemory};
use crate::resolve::cache::ResolveCache;

/// The transforming half of the emitter, which transforms CGP diagnostics before delegating to the
/// real inner emitter. Generic over the inner emitter `E` so the driver can wrap whichever the
/// compiler's default would build for the active error format (a `JsonEmitter` or an
/// `AnnotateSnippetEmitter`) and render like vanilla `rustc` in either. The session holds it
/// through [`DeferringEmitter`], which decides when a diagnostic is transformed.
#[derive(HasField)]
pub struct CgpEmitter<E: Emitter> {
    /// What the tails and the flush own.
    emitter_core: EmitterCore<Self>,
    /// The component-marker → trait-names map. A [`ComponentNameMap`] owns the laziness: its
    /// `fn`-pointer initializer ([`build_name_map_from_tls`]) runs the expensive
    /// whole-trait-graph walk at most once, on the first message that actually needs a
    /// lookup, and never when no diagnostic mentions CGP wiring, so this emitter needs no
    /// candidate pre-check of its own. Built once per compilation is sound because the map
    /// draws only on data fixed for the rest of the compilation (the trait set, the
    /// `IsProviderFor` supertraits, the blanket impls) and stores owned `String`s, not
    /// compiler handles.
    names: ComponentNameMap,
    /// Memoization of the typed resolver's walk, so a wiring mistake re-reported at many sites is
    /// resolved once and reused rather than re-walked per diagnostic (see [`ResolveCache`] and
    /// `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`). Keyed at
    /// **every node** on the region-erased obligation and its context, valued by that node's owned
    /// rustc-free sub-result, so entries persist for the whole compilation like
    /// [`names`](Self::names) and the ledger of the core.
    resolve_cache: ResolveCache,
    /// The memory behind
    /// [`HasRejectedVariantSpans`](crate::emitter::stage::HasRejectedVariantSpans).
    rejected_variant_spans: Vec<Span>,
    /// The memory behind [`HasCgpImplMisuses`](crate::emitter::stage::HasCgpImplMisuses), which the
    /// resolver's step reads to drop a check re-report of a mistake.
    cgp_impl_misuses: CgpImplMisuses,
    /// The memory behind
    /// [`HasReportedCheckMistakes`](crate::emitter::stage::HasReportedCheckMistakes).
    reported_check_mistakes: Vec<CheckMistake>,
    /// The memory behind
    /// [`HasReportedEntryMistakes`](crate::emitter::stage::HasReportedEntryMistakes).
    reported_entry_mistakes: Vec<EntryMistake>,
    /// The memory behind [`HasMacrolessProviders`](crate::emitter::stage::HasMacrolessProviders).
    macroless_providers: Vec<String>,
    /// The memory behind [`HasUnimportedMemory`](crate::emitter::stage::HasUnimportedMemory).
    unimported_memory: UnimportedMemory,
}

impl<E: Emitter> CgpEmitter<E> {
    /// Wrap `inner`, which renders against `source_map`. A note on a panic in the emitter names
    /// `bug_report_url`.
    pub fn new(inner: E, source_map: Option<Arc<SourceMap>>, bug_report_url: &'static str) -> Self {
        Self {
            emitter_core: EmitterCore::<Self>::new(inner, source_map, bug_report_url),
            names: ComponentNameMap::new(build_name_map_from_tls),
            resolve_cache: ResolveCache::new(),
            rejected_variant_spans: Vec::new(),
            cgp_impl_misuses: None,
            reported_check_mistakes: Vec::new(),
            reported_entry_mistakes: Vec::new(),
            macroless_providers: Vec::new(),
            unimported_memory: UnimportedMemory::default(),
        }
    }
}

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
    use cargo_cgp_error_processing::{Claim, Origin};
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

    /// Buffer `diag` as rustc built it.
    pub fn buffer_untransformed(&self, #[implicit] emitter_core: &EmitterCore, diag: Diagnostic) {
        emitter_core.push(BufEntry::Plain(Box::new(diag)));
    }
}

/// Edits the buffer of the core. Each edit holds the buffer's lock for itself alone.
#[cgp_impl(new EditBufferInCore)]
#[use_type(
    HasEmitterCoreType.{open EmitterCore},
    HasDiagnosticType.{Diagnostic = DiagInner},
    HasSpanType.{Span = Span},
    HasReshapeType.{open Reshape},
)]
impl BufferEditor {
    fn drop_where(
        &mut self,
        #[implicit] emitter_core: &EmitterCore,
        is_sibling: &dyn Fn(&Diagnostic) -> bool,
    ) {
        emitter_core.output().buffer.retain(|entry| match entry {
            BufEntry::Plain(diag) => !is_sibling(diag),
            BufEntry::Pending(pending) => !is_sibling(&pending.diag),
            BufEntry::Resolved(_) => true,
        });
    }

    fn reshape_first(
        &mut self,
        #[implicit] emitter_core: &EmitterCore,
        is_use: &dyn Fn(&Diagnostic) -> bool,
        reshape: Reshape,
    ) -> Option<Span> {
        let mut reshape = Some(reshape);
        let mut reshaped = None;
        emitter_core.output().buffer.retain_mut(|entry| {
            let BufEntry::Plain(diag) = entry else {
                return true;
            };
            if !is_use(diag) {
                return true;
            }
            let Some(Reshape { plan, span, .. }) = reshape.take() else {
                return false;
            };
            reshaped = diag.span.primary_span();
            apply_reshape(diag, plan, span);
            true
        });
        reshaped
    }
}

/// Reads the requirements that the name-resolution pass recorded in the output of the core.
#[cgp_impl(new ReadRequirementsFromCore)]
#[use_type(HasEmitterCoreType.{open EmitterCore})]
impl UnprovableRequirementReader {
    fn unprovable_requirements(&self, #[implicit] emitter_core: &EmitterCore) -> Vec<String> {
        emitter_core.output().unprovable_requirements.clone()
    }
}

impl<Context> DeferredTarget for Context
where
    Context: CanTransform
        + HasDiagnosticType<Diagnostic = DiagInner>
        + HasSpanType<Span = Span>
        + for<'tcx> CanRunStage<TyCtxt<'tcx>>
        + for<'tcx> CanPreferCheckEntry<TyCtxt<'tcx>>,
{
    /// Let each stage collect from the batch, contained like a transform, so a consequence is
    /// dropped even when it comes before the mistake it restates.
    fn prepare(&mut self, batch: &[DiagInner]) {
        let _ = contain(|| {
            rustc_middle::ty::tls::with_opt(|tcx| {
                for diag in batch {
                    self.collect_stage(tcx, diag);
                }
            })
        });
    }

    fn transform(&mut self, diag: DiagInner) {
        self.emit_now(diag);
    }

    fn keep_untransformed(&mut self, diag: DiagInner) {
        self.buffer_untransformed(diag);
    }

    fn check_entry_lookup(&self) -> CheckEntryLookup {
        |tcx, span| Self::is_check_entry(tcx, span)
    }
}

/// The [`Emitter`] the session holds: it transforms a diagnostic as it arrives, through the context
/// that it wraps, except while rustc's analysis runs, when it queues the diagnostic to be
/// transformed once the analysis ends ([`crate::emitter::override_required_analysis`]).
pub struct DeferringEmitter<E: Emitter> {
    /// The transforming half, which the processing of the queue shares and locks while it runs. It
    /// is dropped, and so flushes, before `output` is.
    emitter: Arc<SharedTarget>,
    /// The output of the transforming half, for the calls that this emitter only forwards to the
    /// inner emitter.
    output: Arc<Mutex<Output<E>>>,
    /// The source map the inner emitter renders against, kept here because
    /// [`Emitter::source_map`] lends it out, which a value behind the lock cannot be.
    source_map: Option<Arc<SourceMap>>,
}

impl<E: Emitter + DynSend + 'static> DeferringEmitter<E> {
    /// Wrap `context`, and register its output for the panic hook and the whole of it for the
    /// processing of the queue.
    pub fn new<Context>(mut context: Context) -> Self
    where
        Context: HasEmitterType<InnerEmitter = E>
            + HasEmitterCoreType<EmitterCore = EmitterCore<Context>>
            + HasEmitterCore
            + DeferredTarget
            + DynSend
            + 'static,
    {
        let core = context.emitter_core();
        let output = core.output.clone();
        let source_map = core.source_map.clone();
        register_output(&output);
        let emitter: Arc<SharedTarget> = Arc::new(Mutex::new(context));
        register_target(&emitter);
        Self {
            emitter,
            output,
            source_map,
        }
    }
}

impl<E: Emitter> Emitter for DeferringEmitter<E> {
    /// Queue `diag` while the analysis runs, or while the processing of the queue holds the
    /// transforming half, as when a query a transform forced emits. Transform it now otherwise.
    fn emit_diagnostic(&mut self, diag: DiagInner) {
        if is_deferring() {
            return defer(diag);
        }
        match self.emitter.try_lock() {
            Ok(mut emitter) => emitter.transform(diag),
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().transform(diag),
            Err(TryLockError::WouldBlock) => defer(diag),
        }
    }

    fn source_map(&self) -> Option<&SourceMap> {
        self.source_map.as_deref()
    }

    fn emit_artifact_notification(&mut self, path: &Path, artifact_type: &str) {
        lock_output(&self.output)
            .inner
            .emit_artifact_notification(path, artifact_type);
    }

    fn emit_timing_section(&mut self, record: TimingRecord, event: TimingEvent) {
        lock_output(&self.output)
            .inner
            .emit_timing_section(record, event);
    }

    fn emit_future_breakage_report(&mut self, diags: Vec<DiagInner>) {
        lock_output(&self.output)
            .inner
            .emit_future_breakage_report(diags);
    }

    fn emit_unused_externs(&mut self, lint_level: rustc_lint_defs::Level, unused_externs: &[&str]) {
        lock_output(&self.output)
            .inner
            .emit_unused_externs(lint_level, unused_externs);
    }

    fn should_show_explain(&self) -> bool {
        lock_output(&self.output).inner.should_show_explain()
    }

    fn supports_color(&self) -> bool {
        lock_output(&self.output).inner.supports_color()
    }
}

impl<E: Emitter> Drop for DeferringEmitter<E> {
    /// Buffer, untransformed, any diagnostic still queued, so nothing is lost when the compilation
    /// stops early; the transforming half then flushes when its last reference goes.
    fn drop(&mut self) {
        let mut emitter = lock_output(&self.emitter);
        for diag in take_queued() {
            emitter.keep_untransformed(diag);
        }
    }
}

impl<E: Emitter> Drop for CgpEmitter<E> {
    /// Flush the buffered diagnostics when the compiler drops the emitter, the one place with every
    /// diagnostic in hand.
    fn drop(&mut self) {
        self.flush_diagnostics();
    }
}

/// Emit the buffered diagnostics, in the canonical order ([`sort_canonically`]). If the rendering
/// panics, the panic is contained and the buffer is emitted as rustc built it. The `Drop` of each
/// context calls it, since a context that is dropped without it loses its diagnostics.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/merging.md`.
#[cgp_fn(CanFlush)]
#[uses(KnowsCrateFacts)]
#[use_type(HasEmitterCoreType.{open EmitterCore})]
pub fn flush_diagnostics(&self, #[implicit] emitter_core: &EmitterCore) {
    let buffer = std::mem::take(&mut emitter_core.output().buffer);
    let buffer = settle_pending(buffer, &emitter_core.cgp_spans, |header| {
        emitter_core.dedup.records_header(header)
    });
    if buffer.is_empty() {
        return;
    }
    // Emit in the canonical order, so the blocks, each note's elision against the blocks before
    // it, and the repeats merged into an earlier block are the same whatever order rustc
    // produced the diagnostics in.
    let buffer = match emitter_core.source_map.as_deref() {
        // The diagnostics without a span keep their order: those of the analysis were sorted by
        // content in their batch, and rustc's closing lines come last in a fixed order.
        Some(source_map) => {
            sort_canonically(buffer, BufEntry::diag, source_map, Spanless::InArrivalOrder)
        }
        None => buffer,
    };
    let to_emit = render_or_untransformed(
        buffer,
        emitter_core.bug_report_url,
        |buffer| {
            // Only a resolution's note and a merged block are post-processed here, so the
            // ambiguous names are read only when the buffer holds a resolution.
            let ambiguous = if buffer
                .iter()
                .any(|entry| matches!(entry, BufEntry::Resolved(_)))
            {
                self.ambiguous_names(Origin::Rewritten)
            } else {
                &EMPTY_AMBIGUOUS_NAMES
            };
            let repeats = if emitter_core.facts.cgp_used.get() == Some(&true) {
                emitter_core.source_map.as_deref()
            } else {
                None
            };
            render(buffer, ambiguous, repeats)
        },
        |entry, note| entry.untransformed(Some(note)),
    );
    let mut output = emitter_core.output();
    for diag in to_emit {
        output.inner.emit_diagnostic(diag);
    }
}
