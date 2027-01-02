//! Log fields whose type a function writes through an associated type of a type that is no
//! parameter, and one that a pattern takes from a parameter.
//!
//! The tool names the type that an associated type stands for, also inside another type, so
//! `log_projected` and `log_in_option` read as for a `User`. In `log_part`, it follows the pattern
//! into the type of the parameter.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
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
