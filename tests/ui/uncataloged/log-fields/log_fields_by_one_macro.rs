//! Log calls in functions that the program's macros write.
//!
//! `log_functions!` writes two functions that each log a wrong field, and `log_function!` writes
//! one. Each error names the field of its own log call, by the place of the call in the macro and
//! by the use of the macro.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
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
