//! The rustc-free diagnosis model and the diagnostic plan built from it.
//!
//! The driver's typed resolver produces a [`Resolved`], the recovered root causes of a check
//! failure in owned `String` form, and this module turns it into the text the emitter emits.
//! [`PlanResolved::plan_resolved`] composes the wording into a whole [`DiagnosisPlan`] (a rewritten
//! header and the replacement help/note messages); the emitter only maps that plan onto rustc's
//! `DiagInner`. Keeping every piece here rustc-free makes the diagnosis-to-text layer unit-testable
//! without a `TyCtxt`.

mod answer;
mod auto_dispatch_overlap;
mod body_mistake;
mod cause;
mod cgp_impl_misuse;
mod check_tables;
mod class_plan;
mod coalesce;
mod describe;
mod entry_generics;
mod getter_copy;
mod graph;
mod group;
mod help;
mod internal_error;
mod leaf;
mod macro_less_provider;
mod match_whole_leaf;
mod missing_use_provider;
mod node;
mod orphan;
mod overflow;
mod plan;
mod provider_trait_in_uses;
mod reconcile;
mod rejected_derive;
mod requirement;
mod resolved;
mod shared_wordings;
mod similar;
mod span_policy;
mod undeclared;
mod unimported;
mod use_type_misspelling;
mod wiring;
mod wiring_name;
mod wording;

pub use answer::*;
pub use auto_dispatch_overlap::*;
pub use body_mistake::*;
pub use cause::*;
pub use cgp_impl_misuse::*;
pub use check_tables::*;
pub use class_plan::*;
pub use coalesce::*;
pub use describe::*;
pub use entry_generics::*;
pub use getter_copy::*;
pub use graph::*;
pub use group::*;
pub use help::*;
pub use internal_error::*;
pub use leaf::*;
pub use macro_less_provider::*;
pub use match_whole_leaf::*;
pub use missing_use_provider::*;
pub use node::*;
pub use orphan::*;
pub use overflow::*;
pub use plan::*;
pub use provider_trait_in_uses::*;
pub use reconcile::*;
pub use rejected_derive::*;
pub use requirement::*;
pub use resolved::*;
pub use shared_wordings::*;
pub use similar::*;
pub use span_policy::*;
pub use undeclared::*;
pub use unimported::*;
pub use use_type_misspelling::*;
pub use wiring::*;
pub use wiring_name::*;
pub use wording::*;
