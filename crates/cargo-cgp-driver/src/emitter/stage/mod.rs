//! The emitter's stages, one module each, in the order the emitter runs them.
//!
//! A stage with memory of its own is a struct that owns it; a stage without is a function. Each
//! takes only the values it reads and returns an `Option<Claim<Reshape>>`. One stage has two steps:
//! [`undeclared_requirement`] detects the mistake or leaves the diagnostic, and
//! [`UnimportedStage::requirement`] then always claims it.

mod auto_dispatch_overlap;
mod cgp_impl_misuse;
mod consumer_trait_key;
mod derived_component;
mod macroless_provider;
mod magic_body;
mod orphan;
mod provider_trait_in_uses;
mod question_mark;
mod record_rejected_variant;
mod rejected_derive;
mod resolver;
mod structural;
mod undeclared;
mod unimported;
mod unresolved_overflow;
mod wiring_conflict;

pub use auto_dispatch_overlap::*;
pub use cgp_impl_misuse::*;
pub use consumer_trait_key::*;
pub use derived_component::*;
pub use macroless_provider::*;
pub use magic_body::*;
pub use orphan::*;
pub use provider_trait_in_uses::*;
pub use question_mark::*;
pub use record_rejected_variant::*;
pub use rejected_derive::*;
pub use resolver::*;
pub use structural::*;
pub use undeclared::*;
pub use unimported::*;
pub use unresolved_overflow::*;
pub use wiring_conflict::*;
