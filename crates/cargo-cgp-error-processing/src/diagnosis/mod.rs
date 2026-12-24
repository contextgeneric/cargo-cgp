//! The rustc-free diagnosis model and the diagnostic plan built from it.
//!
//! The driver's typed resolver produces a [`Resolved`](cargo_cgp_leaf::Resolved), the recovered
//! root causes of a check failure in owned `String` form, and this module turns it into the text
//! the emitter emits. [`PlanResolved::plan_resolved`] composes the wording into a whole
//! [`DiagnosisPlan`] (a rewritten header and the replacement help/note messages); the emitter only
//! maps that plan onto rustc's `DiagInner`. Keeping every piece here rustc-free makes the
//! diagnosis-to-text layer unit-testable without a `TyCtxt`.

mod group;
mod plan;
mod shared_wordings;
mod wording;

pub use group::*;
pub use plan::*;
pub use shared_wordings::*;
pub use wording::*;
