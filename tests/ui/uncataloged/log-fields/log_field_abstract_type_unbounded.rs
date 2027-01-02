//! A `#[handle_log]` function that logs a field of an abstract type without a `LogValue` bound.
//!
//! `greet_user` imports `User` with `#[use_type(HasUserType.User)]` and logs it. Its definition
//! therefore requires `<__Context__ as HasUserType>::User: LogValue`, which nothing bounds. rustc
//! reports `E0277` at the definition, naming the generated `__Context__`. The tool rewords it as
//! `[CGP-E083]`, which names `greet_user`, with the help to bound the type, as
//! `#[uses(HasUserType<User: LogValue>)]`, or by `Debug` with `?user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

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
