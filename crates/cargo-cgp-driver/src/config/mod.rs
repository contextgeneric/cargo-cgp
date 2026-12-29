//! Well-known strings of the driver's own, passed as compile-time constants into the functions that
//! use them: the crash-report address (`bug_report`), and the compiler flags that it passes or
//! looks for (`rustc_flags`).
//!
//! The names that the driver shares with the front-end are in `cargo-cgp-handshake`, and the names
//! of CGP's items, which the readers of the compiler anchor to by `DefId`, are in
//! `cargo-cgp-item-names`.

mod bug_report;
mod rustc_flags;

pub use bug_report::*;
pub use rustc_flags::*;
