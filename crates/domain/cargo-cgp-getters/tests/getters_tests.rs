//! The unit tests of the mistakes in a getter trait: their wording, the signal of an unmet `Copy`
//! bound, their decision, and their stage.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

pub mod getters;
