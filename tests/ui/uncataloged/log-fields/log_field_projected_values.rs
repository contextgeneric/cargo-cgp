//! Log fields whose type a function writes through an associated type of a type that is no
//! parameter, and one that a pattern takes from a parameter.
//!
//! The tool reads the type of a parameter as the function writes it. An associated type of `u8` is
//! no abstract type, so `log_projected` keeps rustc's `E0277`. Inside another type, as in
//! `log_in_option`, the associated type is printed as it is written. The tool reads no type for a
//! name that a pattern takes from a parameter, so `log_part` keeps rustc's error too.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

pub trait HasItem {
    type Item;
}

impl HasItem for u8 {
    type Item = User;
}

#[cgp_fn]
#[handle_log]
pub fn log_projected(&self, user: &<u8 as HasItem>::Item) {
    log_info!(user = user; "projected");
}

#[cgp_fn]
#[handle_log]
pub fn log_in_option(&self, user: &Option<<u8 as HasItem>::Item>) {
    log_info!(user = user; "option");
}

#[cgp_fn]
#[handle_log]
pub fn log_part(&self, (user, _): (&User, u8)) {
    log_info!(user = user; "part");
}

fn main() {}
