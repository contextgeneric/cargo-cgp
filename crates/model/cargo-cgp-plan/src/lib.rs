#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod class_help;
mod class_plan;
mod coalesced_site;
mod diag_kind;
mod internal_error;
mod span_policy;

pub use class_help::{CanHelpClass, ClassHelper, ClassHelperComponent, NoClassHelp};
pub use class_plan::{CanPlanClass, ClassPlan, ClassPlanner, ClassPlannerComponent, PlanBesideFix};
pub use coalesced_site::COALESCED_SITE_LABEL;
pub use diag_kind::DiagKind;
pub use internal_error::internal_error_note;
pub use span_policy::SpanPolicy;
