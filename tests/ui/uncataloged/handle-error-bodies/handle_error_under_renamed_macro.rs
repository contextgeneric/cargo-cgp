//! The mistakes of `#[handle_error]` and `#[handle_log]` bodies, under a renamed import of
//! `#[cgp_fn]`.
//!
//! The tool knows the host of such a body by the macro's definition, so the import changes nothing,
//! and each of the four mistakes gets its code.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082 CGP-E083

use cgp::prelude::cgp_fn as function;

#[derive(Debug)]
pub struct User;

#[function]
#[handle_error]
pub fn question(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[function]
#[handle_error]
pub fn raise(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error()
}

#[function]
#[handle_error]
pub fn wrap(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().wrap_error("port")
}

#[function]
#[handle_log]
pub fn log_user(&self, user: &User) {
    log_info!(user = user; "user");
}

fn main() {}
