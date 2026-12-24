//! The stage pipeline the emitter runs each diagnostic through.
//!
//! A stage is a provider of the [`Stage`] component, and [`FirstTake`](cargo_cgp_claim::FirstTake)
//! runs a type-level list of them in order, so the list in the wiring that the contexts share
//! states the order. A stage reads the diagnostic through the components of `read`. A [`Reshape`]
//! holds every edit a stage makes to it as data, so [`apply_reshape`] and the emitter's tail write
//! every reshape the same way. A stage edits the diagnostics already buffered through
//! [`CanEditBuffer`].

mod apply;
mod buffered;
mod class_reshape;
mod first_take;
mod read;
mod read_diag_inner;
mod reshape;
mod stage;

pub use apply::*;
pub use buffered::*;
pub use class_reshape::*;
pub use read::*;
pub use read_diag_inner::*;
pub use reshape::*;
pub use stage::*;
