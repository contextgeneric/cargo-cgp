//! Log calls in functions that the program's macros write.
//!
//! The tool finds the fields of an error by the outermost macro call. `log_functions!` writes two
//! functions that each log a wrong field, so the tool counts two, and keeps rustc's errors.
//! `log_function!` writes one, whose field gets a `[CGP-E083]`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

#[derive(Debug)]
pub struct Shop;

macro_rules! log_functions {
    ($first:ident, $second:ident) => {
        #[cgp_fn]
        #[handle_log]
        pub fn $first(&self, user: &User) {
            log_info!(user = user; "first");
        }

        #[cgp_fn]
        #[handle_log]
        pub fn $second(&self, shop: &Shop) {
            log_info!(shop = shop; "second");
        }
    };
}

log_functions!(log_user, log_shop);

macro_rules! log_function {
    ($name:ident) => {
        #[cgp_fn]
        #[handle_log]
        pub fn $name(&self, user: &User) {
            log_info!(user = user; "one");
        }
    };
}

log_function!(log_one);

fn main() {}
