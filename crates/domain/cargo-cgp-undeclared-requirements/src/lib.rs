#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod requirement;
mod signals;
mod unimported;
mod use_type_misspelling;

pub use code::{ABSTRACT_TYPE_NOT_IMPORTED, UNDECLARED_REQUIREMENT};
pub use requirement::{
    PlanUndeclaredRequirement, Requirement, UndeclaredRequirement, plan_undeclared_requirement,
    undeclared_requirement_helps,
};
pub use signals::unresolved_assoc_type;
pub use unimported::{
    PlanUnimportedAbstractType, UnimportedAbstractType, plan_unimported_abstract_type,
    unimported_abstract_type_help,
};
pub use use_type_misspelling::{UseTypeMisspelling, use_type_misspelling_help};
