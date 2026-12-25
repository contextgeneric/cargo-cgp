#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod each_pass;
mod origin;
mod text_pass;

pub use each_pass::EachPass;
pub use origin::Origin;
pub use text_pass::{CanRecoverText, TextPass, TextPassComponent};
