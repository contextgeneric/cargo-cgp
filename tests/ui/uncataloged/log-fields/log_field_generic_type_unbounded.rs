//! A `#[handle_log]` function that logs a field of its generic type without a `LogValue` bound.
//!
//! `show_value<T>` logs `value: &T`, so its definition requires `T: LogValue`. Nothing bounds the
//! parameter. rustc reports `E0277` at the definition. The tool rewords it as `[CGP-E083]`, which
//! names `show_value`, with the help to bound the parameter, as `T: LogValue`, or by `Debug` with
//! `?value`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn show_value<T>(&self, value: &T) {
    log_info!(value = value; "showing");
}
fn main() {}
