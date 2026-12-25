//! A log call with two fields of different types that are not `LogValue`s.
//!
//! rustc reports each type at the call's one caret. The tool cannot tell which field an error is
//! about, so it keeps both of rustc's errors.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
