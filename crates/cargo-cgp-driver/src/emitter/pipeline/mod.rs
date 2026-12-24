//! The part of the stage pipeline that reads and writes rustc's own diagnostic.
//!
//! A stage is a provider of the [`Stage`](cargo_cgp_stage::Stage) component, and
//! [`FirstTake`](cargo_cgp_claim::FirstTake) runs a type-level list of them in order, so the list
//! in the wiring that the contexts share states the order. A stage reads the diagnostic through the
//! components that [`ReadDiagInner`] provides. A [`Reshape`](cargo_cgp_stage::Reshape) holds every
//! edit a stage makes to it as data, so [`apply_reshape`] and the emitter's tail write every
//! reshape the same way.

mod apply;
mod read_diag_inner;

pub use apply::*;
pub use read_diag_inner::*;
