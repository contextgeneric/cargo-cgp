//! The diagnostic-transforming emitter, generic over the context that names its parts:
//! [`DeferringEmitter`] wraps a context that acts on each diagnostic before handing it to a real
//! inner emitter, so the result reaches cargo shaped and rendered like vanilla `rustc`.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/emitter/README.md` and
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/README.md`.

mod attribute_splice;
mod buffer;
mod buffer_pass;
mod check_entry;
mod containment;
mod core_field;
mod crate_facts;
mod deferred;
mod deferring_emitter;
mod diagnostic_resolver;
mod edit;
mod edit_buffer;
mod emitter_core;
mod fallback;
mod flush;
mod flush_diagnostics;
mod generated_names;
mod name_resolution;
mod order;
mod output;
mod pipeline;
mod placement;
mod registry;
mod repeats;
mod resolution;
mod stage;
mod transform;
mod use_type_misspelling;

pub use attribute_splice::drop_attribute_splices;
pub use buffer::*;
pub use check_entry::*;
pub use containment::{contain, install_panic_hooks, is_closed_stdout_panic};
pub use core_field::CoreField;
pub use crate_facts::*;
pub use deferred::{
    DeferredTarget, Handling, KeptFatal, MAX_ROUNDS, SharedTarget, contained_lookup, defer,
    drain_queue, override_required_analysis, transform_deferred, unless_fatal,
};
pub use deferring_emitter::*;
pub use diagnostic_resolver::*;
pub use edit::{PostprocessDiag, PostprocessMultispan, merged_span};
pub use edit_buffer::*;
pub use emitter_core::*;
pub use fallback::*;
pub use flush::*;
pub use flush_diagnostics::*;
pub use generated_names::{drop_generated_name_suggestions, drop_generated_names};
pub use name_resolution::ReshapeNameResolutionErrors;
pub use order::{order_key, sort_canonically};
pub use output::*;
pub use pipeline::*;
pub use placement::*;
pub use registry::{LocalSlot, Registry};
pub use repeats::merge_repeats;
pub use resolution::*;
pub use stage::*;
pub use transform::*;
pub use use_type_misspelling::ReshapeUseTypeMisspellings;
