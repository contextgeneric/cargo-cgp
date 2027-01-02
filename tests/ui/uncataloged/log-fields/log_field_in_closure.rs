//! A log field that is not a `LogValue`, logged inside a closure in a `#[handle_log]` body.
//!
//! `log_users` logs each `User` inside a closure that takes it as a parameter. rustc reports
//! `E0277`, "the trait bound `User: LogValue` is not satisfied in `User`". The tool rewords it as
//! `[CGP-E083]`, which names the field `user` and its type, with the help to log it as `?user`.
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
pub fn log_users(&self, users: Vec<User>) {
    users.into_iter().for_each(|user: User| {
        log_info!(user = user; "user");
    });
}

fn main() {}
