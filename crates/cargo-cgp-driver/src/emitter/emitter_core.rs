//! What the emitter's tails and its flush own, apart from any stage's memory.

use std::sync::{Arc, Mutex, MutexGuard};

use cargo_cgp_coded_header::carries_class_code;
use cargo_cgp_dedup::DedupLedger;
use cargo_cgp_rustc_diag::{is_question_mark_cascade, main_message_text, message_signature};
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_errors::emitter::Emitter;
use rustc_span::source_map::SourceMap;

use crate::emitter::buffer::{BufEntry, PendingEntry, PendingKind, ResolvedEntry};
use crate::emitter::crate_facts::CrateFacts;
use crate::emitter::output::{Output, lock_output};
use crate::emitter::placement::{Placement, placement};
use crate::emitter::resolution::{Resolution, ResolvedFailure};

/// The type of the compiler's own emitter, which each context fixes for its output format.
#[cgp_type]
pub trait HasEmitterType {
    /// The compiler's own emitter.
    type InnerEmitter: Emitter;
}

/// The emitter's core, over the context's own emitter type.
#[cgp_module(HasEmitterCoreType)]
#[use_type(HasEmitterType.InnerEmitter)]
pub mod emitter_core_types {
    use std::sync::{Arc, Mutex};

    use cargo_cgp_dedup::DedupLedger;
    use cgp::prelude::*;
    use rustc_span::Span;
    use rustc_span::source_map::SourceMap;

    use super::{CrateFacts, HasEmitterType, Output};

    /// The state that every diagnostic shares on its way to the compiler's own emitter: the buffer,
    /// what decides whether a diagnostic is shown, and what the edits and the flush read of the
    /// crate.
    #[derive(HasField)]
    pub struct EmitterCore {
        /// The compiler's own emitter and the diagnostics buffered for it, shared with the panic
        /// hook so a compiler crash can print the buffer before its report (see [`Output`]).
        pub output: Arc<Mutex<Output<InnerEmitter>>>,
        /// The source map the inner emitter renders against, kept here as well because
        /// [`Emitter::source_map`](rustc_errors::emitter::Emitter::source_map) lends it out, which
        /// a value behind the lock cannot be.
        pub source_map: Option<Arc<SourceMap>>,
        /// The ledger of CGP diagnostics already emitted this compilation, so a wiring mistake that
        /// surfaces at many sites is shown once and its identical re-reports are suppressed (see
        /// [`finish`](Self::finish)). The keys (the recovered root cause for a resolved diagnostic,
        /// the rendered text for a declined-but-rewritten one, and the coded header) live with the
        /// ledger in `cargo-cgp-dedup`.
        pub dedup: DedupLedger,
        /// The primary spans of every CGP wiring failure this emitter has recognized this
        /// compilation, written by the tails and read by the `?`-cascade stage
        /// ([`QuestionMarkCascade`](crate::emitter::stage::QuestionMarkCascade)) to drop a
        /// downstream `?`-operator cascade on the same expression as it arrives, and by the flush
        /// ([`settle_pending`](crate::emitter::settle_pending)) to drop one that arrived before its
        /// failure.
        pub cgp_spans: Vec<Span>,
        /// The crate facts that the post-processing and the flush read, decided once the compiler
        /// can answer.
        pub facts: CrateFacts,
        /// Where the note on a panic in the emitter asks the reader to report it.
        pub bug_report_url: &'static str,
    }
}

/// A context that holds the emitter's core, for the functions that change it. The getter borrows
/// the whole context, so such a function ends the borrow before it calls the context again, and one
/// that only reads the core takes it as an implicit argument instead.
#[cgp_auto_getter]
#[use_type(HasEmitterCoreType.EmitterCore)]
pub trait HasEmitterCore {
    /// The core.
    fn emitter_core(&mut self) -> &mut EmitterCore;
}

// The methods of `EmitterCore`, on the item the module generates for it, since a module takes no
// impl block.
impl<InnerEmitter> __EmitterCore<InnerEmitter> {
    /// The core around `inner`, which renders against `source_map`, with nothing buffered or
    /// recorded. A note on a panic in the emitter names `bug_report_url`.
    pub fn new(
        inner: InnerEmitter,
        source_map: Option<Arc<SourceMap>>,
        bug_report_url: &'static str,
    ) -> Self {
        Self {
            output: Arc::new(Mutex::new(Output {
                inner,
                buffer: Vec::new(),
                unprovable_requirements: Vec::new(),
            })),
            source_map,
            dedup: DedupLedger::new(),
            cgp_spans: Vec::new(),
            facts: CrateFacts::default(),
            bug_report_url,
        }
    }

    /// The shared output, locked.
    pub fn output(&self) -> MutexGuard<'_, Output<InnerEmitter>> {
        lock_output(&self.output)
    }

    /// Buffer `entry` for the flush.
    pub fn push(&self, entry: BufEntry) {
        self.output().buffer.push(entry);
    }

    /// Record the primary spans of a recognized CGP wiring failure, so a later `?`-operator
    /// cascade on the same expression can be suppressed. Called for every diagnostic the emitter
    /// transforms, before de-duplication, so even a re-report that is itself dropped still anchors
    /// its cascade.
    pub fn record_cgp_spans(&mut self, diag: &DiagInner) {
        self.cgp_spans
            .extend(diag.span.primary_spans().iter().copied());
    }

    /// The rest of a reshape's tail, after the post-processing: record the spans that let a later
    /// `?` cascade on the same expression be dropped, and buffer `diag`.
    pub fn finish_reshaped(&mut self, diag: DiagInner) {
        self.record_cgp_spans(&diag);
        self.push(BufEntry::Plain(Box::new(diag)));
    }

    /// The rest of the final tail, after the post-processing: record a rewritten diagnostic's
    /// spans, de-duplicate it, and buffer it. `original` is the diagnostic as rustc built it.
    pub fn finish(&mut self, diag: DiagInner, original: &DiagInner, resolution: Resolution) {
        let (rewritten, cause_sig, resolution, class_headers) = match resolution {
            Resolution::Drop => return,
            Resolution::Resolved(failure) => {
                let ResolvedFailure {
                    resolved,
                    cause_signature,
                    transformed,
                } = *failure;
                (
                    true,
                    Some(cause_signature),
                    // A failure whose headline gives way to its cause coalesces at flush with
                    // every failure it shares a root cause with; a mismatch or a kept rustc
                    // headline emits on its own. Every resolution defers its note to the flush,
                    // so all of them elide against one another.
                    Some((resolved, transformed.note, transformed.coalesces)),
                    transformed.headers,
                )
            }
            Resolution::Declined { rewritten } => (rewritten, None, None, Vec::new()),
        };
        // A `?`-operator error is a cascade candidate, settled at the flush against every CGP span
        // recorded by then, so it must not record its own.
        let cascade = is_question_mark_cascade(original);
        if rewritten && !cascade {
            // Remember where this wiring failure landed, so a `?`-operator cascade on the same
            // expression is dropped. Recorded before de-duplication, so a re-report that is itself
            // suppressed still anchors its cascade.
            self.record_cgp_spans(&diag);
        }
        if rewritten && self.is_repeat_report(&diag, cause_sig.as_deref(), &class_headers) {
            return;
        }
        // A declined failure the text rewrite reworded restates a resolved failure that records its
        // coded headline; one that arrives later records it after this check, so the flush decides.
        let declined_headers = main_message_text(&diag)
            .filter(|header| rewritten && cause_sig.is_none() && carries_class_code(header))
            .map(str::to_owned)
            .into_iter()
            .collect();
        // Buffer rather than emit now: a resolution has its `root cause:` note rendered at flush,
        // where the emission order lets it elide what an earlier block drew, and a consumer failure
        // is additionally grouped there with every failure sharing one of its root causes.
        // Everything else is emitted verbatim at its place in the flush's order. The flush happens
        // in the emitter's `Drop`, the only point after every diagnostic has arrived.
        let entry = match placement(resolution, cascade, declined_headers) {
            Placement::Resolved((resolved, note, coalescible)) => {
                BufEntry::Resolved(Box::new(ResolvedEntry {
                    coalescible,
                    resolved,
                    note,
                    diag,
                    original: original.clone(),
                }))
            }
            Placement::PendingCascade => BufEntry::Pending(Box::new(PendingEntry {
                diag,
                kind: PendingKind::Cascade,
            })),
            Placement::PendingDeclined { headers } => BufEntry::Pending(Box::new(PendingEntry {
                diag,
                kind: PendingKind::Declined { headers },
            })),
            Placement::Plain => BufEntry::Plain(Box::new(diag)),
        };
        self.push(entry);
    }

    /// Cross-diagnostic de-duplication: a transformed diagnostic whose signature the
    /// [`DedupLedger`] already recorded is a re-report, and only the first in processing order is
    /// shown.
    ///
    /// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/merging.md` for the keys and
    /// `cgp-knowledge-base/cargo-cgp/implementation/emitter/order.md` for the order.
    pub fn is_repeat_report(
        &mut self,
        diag: &DiagInner,
        cause_sig: Option<&str>,
        class_headers: &[String],
    ) -> bool {
        let headers: Vec<&str> = if class_headers.is_empty() {
            main_message_text(diag).into_iter().collect()
        } else {
            class_headers.iter().map(String::as_str).collect()
        };
        self.dedup
            .check_and_record(cause_sig, || message_signature(diag), &headers)
    }
}
