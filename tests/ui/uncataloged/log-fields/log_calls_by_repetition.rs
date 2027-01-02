//! Log calls that a repetition of a macro writes at one place, and calls of one macro that is used
//! twice.
//!
//! `log_each!` writes three functions whose log calls share their place, and two of them log a
//! wrong field. The type of each error tells which of the two it is about. Each use of `log_one!`
//! writes one call, which stands apart from that of the other use. No key is the name of the
//! variable that it records, so no help writes a shorthand over it.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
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
