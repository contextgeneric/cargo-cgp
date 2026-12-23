//! The emitter's stages, one module for each subject.
//!
//! A stage is a provider of the [`Stage`](crate::emitter::pipeline::Stage) component, and the list
//! in the wiring that the contexts share gives the order. What a stage remembers between
//! diagnostics is a field of the context's memory, behind an accessor trait beside the stage. The
//! resolver's step, which follows the list, is here too.

mod auto_dispatch_overlap;
mod cgp_impl_misuse;
mod check_tables;
mod composite_step;
mod consumer_trait_key;
mod derived_component;
mod entry_generics;
mod getter_copy;
mod macroless_provider;
mod magic_body;
mod orphan;
mod provider_trait_in_uses;
mod question_mark;
mod record_rejected_variant;
mod rejected_derive;
mod report_once;
mod resolver;
mod undeclared;
mod unimported;
mod unresolved_overflow;
mod wiring_conflict;

pub use auto_dispatch_overlap::*;
pub use cgp_impl_misuse::*;
pub use check_tables::*;
pub use composite_step::*;
pub use consumer_trait_key::*;
pub use derived_component::*;
pub use entry_generics::*;
pub use getter_copy::*;
pub use macroless_provider::*;
pub use magic_body::*;
pub use orphan::*;
pub use provider_trait_in_uses::*;
pub use question_mark::*;
pub use record_rejected_variant::*;
pub use rejected_derive::*;
pub use resolver::*;
pub use undeclared::*;
pub use unimported::*;
pub use unresolved_overflow::*;
pub use wiring_conflict::*;
