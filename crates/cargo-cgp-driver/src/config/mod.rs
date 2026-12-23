//! Well-known strings that the driver shares with the front-end or passes to the compiler.
//!
//! They are compile-time constants passed into the functions that use them: the contract with the
//! front-end and the crash-report address (`front_end`), and the compiler flags the driver injects
//! (`rustc_flags`). The names of CGP's items, which the resolver and the detectors anchor to by
//! `DefId`, are in `cargo-cgp-item-names`.

mod front_end;
mod rustc_flags;

pub use front_end::*;
pub use rustc_flags::*;
