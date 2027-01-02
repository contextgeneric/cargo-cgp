//! The [`Emitter`] that the session holds, over any context that transforms diagnostics.

use std::path::Path;
use std::sync::{Arc, Mutex, TryLockError};

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{CanRunStage, HasDiagnosticType};
use rustc_data_structures::marker::DynSend;
use rustc_errors::DiagInner;
use rustc_errors::emitter::{Emitter, TimingEvent};
use rustc_errors::timings::TimingRecord;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::deferred::{SharedTarget, is_deferring, register_target, take_queued};
use crate::output::lock_output;
use crate::{
    CanPreferCheckEntry, CanTransform, CheckEntryLookup, DeferredTarget, EmitterCore,
    HasEmitterCore, HasEmitterCoreType, HasEmitterType, Output, contain, defer,
    is_from_own_question, register_output,
};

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
/// transformed once the analysis ends ([`crate::override_required_analysis`]).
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
    /// transforming half, as when a query a transform forced emits. Transform it now otherwise. A
    /// warning that a question of the tool caused is left out ([`is_from_own_question`]).
    fn emit_diagnostic(&mut self, diag: DiagInner) {
        if is_deferring() {
            return defer(diag);
        }
        match self.emitter.try_lock() {
            Ok(mut emitter) => emitter.transform(diag),
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().transform(diag),
            Err(TryLockError::WouldBlock) if is_from_own_question(&diag) => {}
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
