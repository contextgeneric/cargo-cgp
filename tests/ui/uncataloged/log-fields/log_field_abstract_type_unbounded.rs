//! A `#[handle_log]` function that logs a field of an abstract type without a `LogValue` bound.
//!
//! `greet_user` imports `User` with `#[use_type(HasUserType.User)]` and logs it. Its definition
//! therefore requires `<__Context__ as HasUserType>::User: LogValue`, which nothing bounds. rustc
//! reports `E0277` at the definition, naming the generated `__Context__`, and the tool passes it
//! through. The fix bounds the type, as `#[uses(HasUserType<User: LogValue>)]`, or logs it through
//! `Debug`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasUserType {
    type User;
}

#[cgp_fn]
#[handle_log]
#[use_type(HasUserType.User)]
pub fn greet_user(&self, user: &User) {
    log_info!(user = user; "greeting");
}
fn main() {}
