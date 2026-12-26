#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod copy_facts;
mod getter_copy;
mod getter_copy_decision;
mod getter_copy_stage;
mod signals;

pub use code::GETTER_RETURNS_NON_COPY;
pub use copy_facts::{
    CanCheckCopy, CanListCopiedReturns, CopiedReturn, CopiedReturnLister,
    CopiedReturnListerComponent, CopyChecker, CopyCheckerComponent, HasCopiedReturnType,
};
pub use getter_copy::{
    GetterReturnsNonCopy, OwnedGetter, PlanGetterReturnsNonCopy, getter_returns_non_copy_helps,
    plan_getter_returns_non_copy,
};
pub use getter_copy_decision::ClassifyGetterReturnsNonCopy;
pub use getter_copy_stage::GetterReturnsNonCopyStage;
pub use signals::{is_copy_bound_text, is_copy_value_note_text};
