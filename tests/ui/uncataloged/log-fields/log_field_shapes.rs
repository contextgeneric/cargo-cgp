//! Log fields that are not `LogValue`s, from a local binding and two in one call.
//!
//! `log_local` logs a `User` that a `let` binds. rustc's `E0277` for it reads "the trait bound
//! `User: LogValue` is not satisfied in `User`". `log_pair` logs two `User`s in one `log_info!`
//! call, for which rustc reports one `E0277`. The tool's `[CGP-E083]` for the pair names both
//! fields, and its help writes the shorthand of each.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User {
    pub id: u32,
}

#[cgp_fn]
#[handle_log]
pub fn log_local(&self, id: u32) {
    let user = User { id };
    log_info!(user = user; "local");
}

#[cgp_fn]
#[handle_log]
pub fn log_pair(&self, first: &User, second: &User) {
    log_info!(first = first, second = second; "pair");
}

fn main() {}
