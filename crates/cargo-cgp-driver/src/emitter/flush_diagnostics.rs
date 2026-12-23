//! The flush of what the emitter's core holds.

use cargo_cgp_error_processing::Origin;
use cargo_cgp_error_processing::order::Spanless;
use cgp::prelude::*;
use rustc_errors::emitter::Emitter;

use crate::emitter::buffer::{BufEntry, settle_pending};
use crate::emitter::crate_facts::{EMPTY_AMBIGUOUS_NAMES, KnowsCrateFacts};
use crate::emitter::emitter_core::{EmitterCore, HasEmitterCoreType};
use crate::emitter::fallback::render_or_untransformed;
use crate::emitter::flush::CanRenderBuffer;
use crate::emitter::order::sort_canonically;

/// Emit the buffered diagnostics, in the canonical order ([`sort_canonically`]). If the rendering
/// panics, the panic is contained and the buffer is emitted as rustc built it. The `Drop` of each
/// context calls it, since a context that is dropped without it loses its diagnostics.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/merging.md`.
#[cgp_fn(CanFlush)]
#[uses(KnowsCrateFacts, CanRenderBuffer)]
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
            self.render_buffer(buffer, ambiguous, repeats)
        },
        |entry, note| entry.untransformed(Some(note)),
    );
    let mut output = emitter_core.output();
    for diag in to_emit {
        output.inner.emit_diagnostic(diag);
    }
}
