//! The three mistakes of a `#[handle_error]` body in a `#[cgp_module]`, one of them in a private
//! function.
//!
//! The module lowers its public and its private functions into two impls, and the tool knows both
//! as the module's.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082

use cgp::prelude::*;

#[cgp_module]
#[handle_error]
pub mod ports {
    pub fn raise(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().raise_error()
    }

    pub fn wrap(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().wrap_error("port")
    }

    fn question(&self, raw: &str) -> Result<u16, Error> {
        Ok(raw.parse::<u16>()?)
    }
}

fn main() {}
