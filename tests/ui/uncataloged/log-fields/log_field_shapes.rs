//! Log fields that are not `LogValue`s, from a local binding and two in one call.
//!
//! `log_local` logs a `User` that a `let` binds, and rustc's `E0277` reads "the trait bound `User:
//! LogValue` is not satisfied in `User`". `log_pair` logs two `User`s in one `log_info!` call, and
//! the two fields share the call's caret and rustc's message, so rustc reports one `E0277` for
//! both. The tool rewords the local's error as `[CGP-E083]`, with the help to log it as `?user`. It
//! keeps rustc's error for the pair, whose one error stands for two fields.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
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
