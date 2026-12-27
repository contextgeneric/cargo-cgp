#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_lint_defs;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod buffer_pass;
mod check_entry;
mod containment;
mod core_field;
mod crate_facts;
mod deferred;
mod deferring_emitter;
mod diagnostic_resolver;
mod edit_buffer;
mod emitter_core;
mod fallback;
mod flush_diagnostics;
mod generated_names;
mod order;
mod order_detail;
mod output;
mod own_questions;
mod placement;
mod question_mark;
mod read_diag_inner;
mod registry;
mod resolution;
mod transform;

pub use buffer_pass::buffer_pass;
pub use check_entry::{
    CanPreferCheckEntry, CheckEntryLookup, CheckEntryPreferrer, CheckEntryPreferrerComponent,
};
pub use containment::{contain, install_panic_hooks, is_closed_stdout_panic};
pub use crate_facts::{
    CanDropMacroSuggestions, CanPostprocess, CanReadCrateFacts, CrateFactReader,
    CrateFactReaderComponent, CrateFacts, KnowsCrateFacts,
};
pub use deferred::{
    DeferredTarget, Handling, contained_lookup, defer, drain_queue, override_required_analysis,
    transform_deferred, unless_fatal,
};
pub use deferring_emitter::DeferringEmitter;
pub use diagnostic_resolver::{
    CanResolveDiagnostic, DiagnosticResolver, DiagnosticResolverComponent,
};
pub use edit_buffer::{EditBufferInCore, ReadHeadersFromCore, ReadRequirementsFromCore};
pub use emitter_core::{
    EmitterCore, HasEmitterCore, HasEmitterCoreType, HasEmitterType,
    InnerEmitterTypeProviderComponent,
};
pub use fallback::{render_or_untransformed, transform_or_original};
pub use flush_diagnostics::CanFlush;
pub use generated_names::{drop_buffered_macro_suggestions, drop_generated_names};
pub use order::{order_key, sort_canonically};
pub use output::{
    Output, flush_registered_output, record_early_headers, record_unprovable_requirements,
    register_output, with_registered_buffer,
};
pub use own_questions::{TransformingHere, is_from_own_question};
pub use placement::{Placement, placement};
pub use question_mark::QuestionMarkCascade;
pub use read_diag_inner::ReadDiagInner;
pub use registry::{LocalSlot, Registry};
pub use resolution::{Resolution, ResolvedFailure, TransformedResolution};
pub use transform::CanTransform;
