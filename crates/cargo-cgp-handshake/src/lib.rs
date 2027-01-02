#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod names;
mod version;

pub use names::{EXPAND_FLAG, EXPAND_ITEM_FLAG, NO_MANAGE_ENV, SYSROOT_ENV};
pub use version::{DriverVersion, parse_driver_version, version_record};
