//! A log call with two fields of different types that are not `LogValue`s.
//!
//! rustc reports each type at the call's one caret. The tool compares the type of each error with
//! those of the fields, so each `[CGP-E083]` names the field of its own type.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

#[derive(Debug)]
pub struct Shop;

#[cgp_fn]
#[handle_log]
pub fn log_both(&self, user: &User, shop: &Shop) {
    log_info!(user = user, shop = shop; "both");
}

fn main() {}
