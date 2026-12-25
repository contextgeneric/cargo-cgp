//! The emitter's stages, one module for each subject.
//!
//! A stage is a provider of the [`Stage`](cargo_cgp_stage::Stage) component, and the list
//! in the wiring that the contexts share gives the order. What a stage remembers between
//! diagnostics is a field of the context's memory, behind an accessor trait beside the stage. The
//! resolver's step, which follows the list, is here too.

mod auto_dispatch_overlap;
mod composite_step;
mod getter_copy;
mod magic_body;
mod question_mark;
mod record_rejected_variant;
mod rejected_derive;
mod requirement_stage;
mod resolver;
mod unimported_memory;
mod unimported_stage;

pub use auto_dispatch_overlap::*;
pub use composite_step::*;
pub use getter_copy::*;
pub use magic_body::*;
pub use question_mark::*;
pub use record_rejected_variant::*;
pub use rejected_derive::*;
pub use requirement_stage::*;
pub use resolver::*;
pub use unimported_memory::*;
pub use unimported_stage::*;
