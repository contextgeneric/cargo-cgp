//! Log calls that a repetition of a macro writes at one place, and calls of one macro that is used
//! twice.
//!
//! `log_each!` writes three functions whose log calls share their place, and two of them log a
//! wrong field. The tool counts the two fields as those of one call, and keeps rustc's errors. Each
//! use of `log_one!` writes one call, whose field gets a `[CGP-E083]`.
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

macro_rules! log_each {
    ($($name:ident: $key:ident, $ty:ty;)*) => {
        $(
            #[cgp_fn]
            #[handle_log]
            pub fn $name(&self, id: u32, value: &$ty) {
                log_info!(id = id, $key = value; "each");
            }
        )*
    };
}

log_each! {
    log_port: port, u16;
    log_user: user, User;
    log_shop: shop, Shop;
}

macro_rules! log_one {
    ($name:ident, $key:ident, $ty:ty) => {
        #[cgp_fn]
        #[handle_log]
        pub fn $name(&self, value: &$ty) {
            log_info!($key = value; "one");
        }
    };
}

log_one!(log_seller, seller, User);
log_one!(log_branch, branch, Shop);

fn main() {}
