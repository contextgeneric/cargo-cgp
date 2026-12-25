#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod message;
mod names;
mod parse;
mod text;

pub use code::PROVIDER_TRAIT_UNIMPLEMENTED;
pub use message::{RewriteMessage, RewriteRequiredFor, RewriteTraitBound, render_trait_generics};
pub use names::{ComponentNameMap, ComponentTraitNames};
pub use parse::{ParsedTraitBound, parse_trait_bound};
pub use text::{last_segment, split_generics, split_top_level};
