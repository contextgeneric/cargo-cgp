#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod getter_copy;
mod signals;

pub use code::GETTER_RETURNS_NON_COPY;
pub use getter_copy::{
    GetterReturnsNonCopy, OwnedGetter, PlanGetterReturnsNonCopy, getter_returns_non_copy_helps,
    plan_getter_returns_non_copy,
};
pub use signals::is_copy_bound_text;
