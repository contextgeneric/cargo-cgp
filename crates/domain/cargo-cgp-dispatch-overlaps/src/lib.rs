#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod auto_dispatch_overlap;
mod auto_dispatch_overlap_decision;
mod auto_dispatch_overlap_stage;
mod code;
mod impl_facts;
mod signals;

pub use auto_dispatch_overlap::{
    AutoDispatchOverlap, OverlapTarget, PlanAutoDispatchOverlap, auto_dispatch_overlap_help,
    auto_dispatch_overlap_note, plan_auto_dispatch_overlap,
};
pub use auto_dispatch_overlap_decision::{ClassifyAutoDispatchOverlap, ImplOverlap, OverlapOf};
pub use auto_dispatch_overlap_stage::AutoDispatchOverlapStage;
pub use code::AUTO_DISPATCH_OVERLAP;
pub use impl_facts::{
    AutoDispatchImplRecognizer, AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizer,
    BuiltInTypeRecognizerComponent, CanRecognizeAutoDispatchImpl, CanRecognizeBuiltInType,
};
pub use signals::{NamedConflict, is_open_conflict_text};
