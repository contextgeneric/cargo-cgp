//! Log fields whose types the tool does not read: a struct's field, and the result of a closure's
//! call.
//!
//! `log_struct_field` and `log_unread` keep rustc's `E0277`. `log_unread_beside_read` logs such a
//! value beside one that the tool reads. Both errors stand at one place, so the tool words each one
//! as the `[CGP-E083]` of `user`, and shows it once. Nothing tells that `shop` fails too.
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

#[derive(Debug)]
pub struct Shop;

#[cgp_fn]
#[handle_log]
pub fn log_struct_field(&self, user: &User) {
    log_info!(id = user.id; "field");
}

#[cgp_fn]
#[handle_log]
pub fn log_unread(&self) {
    let make = || Shop;
    log_info!(shop = make(); "unread");
}

#[cgp_fn]
#[handle_log]
pub fn log_unread_beside_read(&self, user: &User) {
    let make = || Shop;
    log_info!(user = user, shop = make(); "both");
}

fn main() {}
