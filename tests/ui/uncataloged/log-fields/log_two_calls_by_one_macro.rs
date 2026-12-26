//! Functions with two log calls each, which a macro of the program writes, and one field that is
//! not a `LogValue`.
//!
//! The wrong field is `user` in both functions, once at the same position as the `id` of the first
//! call and once after another field. Each error names `user`, since a field takes its key from its
//! own call.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

macro_rules! log_same_position {
    ($name:ident) => {
        #[cgp_fn]
        #[handle_log]
        pub fn $name(&self, user: &User) {
            log_info!(id = 1_u32; "first");
            log_info!(user = user; "second");
        }
    };
}

macro_rules! log_later_position {
    ($name:ident) => {
        #[cgp_fn]
        #[handle_log]
        pub fn $name(&self, user: &User) {
            log_info!(id = 1_u32; "first");
            log_info!(shop = 2_u32, user = user; "second");
        }
    };
}

log_same_position!(greet);
log_later_position!(welcome);

fn main() {}
