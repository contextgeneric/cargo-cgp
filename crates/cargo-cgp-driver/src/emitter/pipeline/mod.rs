//! The stage pipeline the emitter runs each diagnostic through.
//!
//! Each stage reads the diagnostic and returns an `Option<Claim<Reshape>>`: `None` leaves it to the
//! next stage, `Claim::Drop` drops it as a consequence of a failure already reported, and
//! `Claim::Take` reshapes it. A [`Reshape`] holds every edit a stage makes as data (the class's
//! wording, the span to keep, and an edit of the diagnostics already buffered), so
//! [`apply_reshape`] and the emitter's tail write every reshape the same way.

mod apply;
mod reshape;

pub use apply::*;
pub use reshape::*;
