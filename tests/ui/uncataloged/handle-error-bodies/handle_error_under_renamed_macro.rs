//! The mistakes of `#[handle_error]` and `#[handle_log]` bodies, under a renamed import of
//! `#[cgp_fn]`.
//!
//! The tool knows the host of such a body by the macro's name in the source, which the import
//! changes. So it keeps rustc's four errors, which name the generated `__Context__` or a trait of
//! CGP's.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
