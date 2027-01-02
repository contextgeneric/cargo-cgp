//! What the context of every output format remembers between diagnostics.

use cargo_cgp_check_tables::ReportedCheck;
use cargo_cgp_entry_generics::EntryMistake;
use cargo_cgp_rewrite::ComponentNameMap;
use cargo_cgp_rustc_context::RustcCache;
use cargo_cgp_rustc_name_map::build_name_map_from_tls;
use cargo_cgp_trait_misuse::{CgpImplMisuses, MissingMarkerImpl};
use cargo_cgp_undeclared_requirements::UnimportedMemory;
use cgp::prelude::*;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// What the resolver and the stages remember between diagnostics, beside the emitter's core. Each
/// context dereferences to it, so a provider reads its fields as the context's own.
#[derive(HasField)]
pub struct EmitterMemory {
    /// The component-marker → trait-names map. A [`ComponentNameMap`] owns the laziness: its
    /// `fn`-pointer initializer ([`build_name_map_from_tls`]) runs the expensive
    /// whole-trait-graph walk at most once, on the first message that actually needs a
    /// lookup, and never when no diagnostic mentions CGP wiring, so the emitter needs no
    /// candidate pre-check of its own. Built once per compilation is sound because the map
    /// draws only on data fixed for the rest of the compilation (the trait set, the
    /// `IsProviderFor` supertraits, the blanket impls) and stores owned `String`s, not
    /// compiler handles.
    names: ComponentNameMap,
    /// Memoization of the typed resolver's walk, so a wiring mistake re-reported at many sites is
    /// resolved once and reused rather than re-walked per diagnostic (see [`RustcCache`] and
    /// `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`). Keyed at
    /// **every node** on the region-erased obligation and its context, valued by that node's owned
    /// rustc-free sub-result, so entries persist for the whole compilation like
    /// [`names`](Self::names) and the core's ledger.
    resolve_cache: RustcCache,
    /// The memory behind
    /// [`HasRejectedVariantSpans`](cargo_cgp_rejected_derives::HasRejectedVariantSpans).
    rejected_variant_spans: Vec<Span>,
    /// The memory behind [`HasCgpImplMisuses`](cargo_cgp_trait_misuse::HasCgpImplMisuses), which
    /// the resolver's step reads to drop a check re-report of a mistake.
    cgp_impl_misuses: CgpImplMisuses,
    /// The memory behind
    /// [`HasReportedCheckMistakes`](cargo_cgp_check_tables::HasReportedCheckMistakes).
    reported_check_mistakes: Vec<ReportedCheck<DefId, Span>>,
    /// The memory behind
    /// [`HasReportedEntryMistakes`](cargo_cgp_entry_generics::HasReportedEntryMistakes).
    reported_entry_mistakes: Vec<(DefId, EntryMistake)>,
    /// The memory behind [`HasReportedHeaders`](cargo_cgp_wiring_names::HasReportedHeaders).
    reported_headers: Vec<DefId>,
    /// The memory behind
    /// [`HasMissingMarkerImpls`](cargo_cgp_trait_misuse::HasMissingMarkerImpls).
    missing_marker_impls: Vec<MissingMarkerImpl>,
    /// The memory behind
    /// [`HasUnimportedMemory`](cargo_cgp_undeclared_requirements::HasUnimportedMemory).
    unimported_memory: UnimportedMemory<DefId>,
}

impl Default for EmitterMemory {
    /// A memory with nothing recorded, whose names are read from the compiler on the first lookup.
    fn default() -> Self {
        Self {
            names: ComponentNameMap::new(build_name_map_from_tls),
            resolve_cache: RustcCache::default(),
            rejected_variant_spans: Vec::new(),
            cgp_impl_misuses: None,
            reported_check_mistakes: Vec::new(),
            reported_entry_mistakes: Vec::new(),
            reported_headers: Vec::new(),
            missing_marker_impls: Vec::new(),
            unimported_memory: UnimportedMemory::default(),
        }
    }
}
