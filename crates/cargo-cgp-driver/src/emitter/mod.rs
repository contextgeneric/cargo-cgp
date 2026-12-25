//! The passes over the diagnostics that name resolution reported, and the resolver's step.

mod name_resolution;
mod stage;
mod use_type_misspelling;

pub use name_resolution::ReshapeNameResolutionErrors;
pub use stage::*;
pub use use_type_misspelling::ReshapeUseTypeMisspellings;
