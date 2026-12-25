#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod chain;
mod message_cx;

pub use chain::{PostprocessFragments, PostprocessText};
pub use message_cx::{
    HasAmbiguousNames, HasMessageCx, MessageCxBuilder, MessageCxBuilderComponent,
};
