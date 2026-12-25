//! The passes over the diagnostics that name resolution reported, and the resolver's step.

mod stage;
mod use_type_misspelling;

pub use stage::*;
pub use use_type_misspelling::ReshapeUseTypeMisspellings;
