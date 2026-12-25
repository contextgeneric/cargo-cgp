//! Log fields that are not `LogValue`s, from an implicit argument, a call, under another key,
//! behind references, and at a level chosen at runtime.
//!
//! The tool names each field by its key and its type without references. Its help writes the
//! shorthand over the key, as `?who`, which records a variable `who`. That does not fit
//! `log_other_key`, whose variable is `user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User {
    pub id: Id,
}

#[derive(Debug)]
pub struct Id;

fn make_user() -> User {
    User { id: Id }
}

#[cgp_fn]
#[handle_log]
pub fn log_implicit(&self, #[implicit] user: &User) {
    log_info!(user = user; "implicit");
}

#[cgp_fn]
#[handle_log]
pub fn log_call(&self) {
    log_info!(user = make_user(); "call");
}

#[cgp_fn]
#[handle_log]
pub fn log_other_key(&self, user: &User) {
    log_info!(who = user, r#type = 1_u32; "key");
}

#[cgp_fn]
#[handle_log]
pub fn log_references(&self, user: &&mut User) {
    log_info!(user = user; "references");
}

#[cgp_fn]
#[handle_log]
pub fn log_any(&self, level: cgp::core::log::AnyLogLevel, user: &User) {
    log_any_level!(level, user = user; "any");
}

fn main() {}
