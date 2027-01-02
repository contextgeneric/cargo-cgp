#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod overflow;
mod recursion_limit;

pub use code::{GROWING_LOOKUP, WIRING_CYCLE};
pub use overflow::{
    OverflowExplanation, OverflowReason, OverflowStep, WiringOverflow, endless_lookup_headline,
    growing_lookup_note, wiring_overflow_help, wiring_overflow_reason,
};
pub use recursion_limit::is_recursion_limit_help_text;
