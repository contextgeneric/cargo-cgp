//! A `#[handle_log]` function that logs a field of its generic type without a `LogValue` bound.
//!
//! `show_value<T>` logs `value: &T`, so its definition requires `T: LogValue`, which nothing
//! bounds. rustc reports `E0277` at the definition. The tool keeps the error without rustc's
//! suggestion to write the bound after `#[cgp_fn]`. The fix bounds the parameter, as `T: LogValue`,
//! or as `T: Debug` with `?value`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn show_value<T>(&self, value: &T) {
    log_info!(value = value; "showing");
}
fn main() {}
