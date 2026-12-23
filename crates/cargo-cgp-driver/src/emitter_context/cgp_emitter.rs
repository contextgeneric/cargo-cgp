//! The context that the driver installs.

use std::sync::Arc;

use cargo_cgp_error_processing::rewrite::ComponentNameMap;
use cargo_cgp_error_processing::{CheckMistake, EntryMistake};
use cgp::prelude::*;
use rustc_errors::emitter::Emitter;
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::component_map::build_name_map_from_tls;
use crate::emitter::{CanFlush, CgpImplMisuses, EmitterCore, UnimportedMemory};
use crate::resolve::cache::ResolveCache;

/// The transforming half of the emitter, which transforms CGP diagnostics before delegating to the
/// real inner emitter. Generic over the inner emitter `E` so the driver can wrap whichever the
/// compiler's default would build for the active error format (a `JsonEmitter` or an
/// `AnnotateSnippetEmitter`) and render like vanilla `rustc` in either. The session holds it
/// through [`DeferringEmitter`](crate::emitter::DeferringEmitter), which decides when a diagnostic
/// is transformed.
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
    /// [`HasRejectedVariantSpans`](crate::emitter::HasRejectedVariantSpans).
    rejected_variant_spans: Vec<Span>,
    /// The memory behind [`HasCgpImplMisuses`](crate::emitter::HasCgpImplMisuses), which the
    /// resolver's step reads to drop a check re-report of a mistake.
    cgp_impl_misuses: CgpImplMisuses,
    /// The memory behind
    /// [`HasReportedCheckMistakes`](crate::emitter::HasReportedCheckMistakes).
    reported_check_mistakes: Vec<CheckMistake>,
    /// The memory behind
    /// [`HasReportedEntryMistakes`](crate::emitter::HasReportedEntryMistakes).
    reported_entry_mistakes: Vec<EntryMistake>,
    /// The memory behind [`HasMacrolessProviders`](crate::emitter::HasMacrolessProviders).
    macroless_providers: Vec<String>,
    /// The memory behind [`HasUnimportedMemory`](crate::emitter::HasUnimportedMemory).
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

impl<E: Emitter> Drop for CgpEmitter<E> {
    /// Flush the buffered diagnostics when the compiler drops the emitter, the one place with every
    /// diagnostic in hand.
    fn drop(&mut self) {
        self.flush_diagnostics();
    }
}
