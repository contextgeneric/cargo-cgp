//! Functions with two log calls each, which a macro of the program writes, and one field that is
//! not a `LogValue`.
//!
//! The tool finds the keys of an error by the outermost macro call, and takes the first key at the
//! field's position. In `greet` that is the first call's, so the `[CGP-E083]` names `id`, a field
//! that is a `LogValue`, and not `user`. In `welcome` the first call has one field alone, so the
//! key at the second position is `user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
