#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod members;
mod partial_value;
mod read;

pub use members::{Marker, PartialMembers};
pub use partial_value::{PartialKind, PartialValue};
pub use read::{
    CanReadPartial, HasPartialReadType, PartialRead, PartialReader, PartialReaderComponent,
};
