//! Recovering an entry that a check table lists twice from the generated items that the compiler's
//! error lands on.
//!
//! The compiler rejects the two identical check impls that the entry generates, and names only
//! those. The detector confirms the mistake from the items at the error's caret and fills its
//! rustc-free model, which the emitter words as a
//! [`CheckMistake`](cargo_cgp_check_tables::CheckMistake).

mod duplicate_check;

pub use duplicate_check::*;
