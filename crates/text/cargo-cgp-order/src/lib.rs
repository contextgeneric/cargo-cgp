#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod order;

pub use order::{OrderKey, SpanPlace, Spanless, preferred_first, sort_by_order_key};
