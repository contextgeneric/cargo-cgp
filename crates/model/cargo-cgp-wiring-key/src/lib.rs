#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod typeable_key;
mod wiring_key;

pub use typeable_key::is_typeable_key;
pub use wiring_key::WiringKey;
