#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod missing_use_provider;
mod undeclared_trait;

pub use code::{INNER_PROVIDER_NOT_IMPORTED, UNDECLARED_TRAIT};
pub use missing_use_provider::{
    MissingUseProvider, PlanMissingUseProvider, missing_use_provider_help,
    plan_missing_use_provider,
};
pub use undeclared_trait::{
    PlanUndeclaredTrait, UndeclaredTrait, plan_undeclared_trait, undeclared_trait_help,
};
