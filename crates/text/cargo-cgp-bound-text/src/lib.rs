#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod bound_instance;
mod erased_bound;
mod lifetime_instance;

pub use bound_instance::{is_instance_of_bound, is_instance_of_type};
pub use erased_bound::{has_object_lifetime, is_bound_of_erased};
pub use lifetime_instance::{is_instance_over_lifetimes, split_binder};
