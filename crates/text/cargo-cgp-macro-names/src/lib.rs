#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod dispatch_walk;
mod invocation;
mod reserved;

pub use dispatch_walk::dispatch_walk_name;
pub use invocation::invokes_macro;
pub use reserved::{
    ELIDED_LIFETIME_HELP, elide_generated_lifetimes, is_reserved_name, reserved_names,
};
