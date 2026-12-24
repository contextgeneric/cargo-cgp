//! Deciding which mistake in a check table an error is about, and reading from the compiler what
//! the decisions ask.

mod check_facts;
mod check_trait_name;
mod readers;
mod unit_parameters_decision;

pub use check_facts::*;
pub use check_trait_name::*;
pub use readers::*;
pub use unit_parameters_decision::*;
