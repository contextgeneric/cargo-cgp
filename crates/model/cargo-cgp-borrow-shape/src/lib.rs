#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod borrow_shape;

pub use borrow_shape::{BorrowShape, borrowed_type};
