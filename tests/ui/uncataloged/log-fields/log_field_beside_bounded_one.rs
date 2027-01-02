//! A log call with two fields, of which the function's own bound makes one a `LogValue`.
//!
//! `show_pair` bounds `T: LogValue`, so `value` can be logged, and `User` derives only `Debug`.
//! Both fields share the call's caret. rustc reports `E0277` for `User` alone. The tool rewords it
//! as `[CGP-E083]`, which names `user`, with the help to log it through `Debug`, as `?user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::core::log::LogValue;
use cgp::prelude::*;

#[derive(Debug)]
pub struct User {
    pub id: u32,
}

#[cgp_fn]
#[handle_log]
pub fn show_pair<T: LogValue>(&self, value: &T, user: &User) {
    log_info!(value = value, user = user; "pair");
}

fn main() {}
