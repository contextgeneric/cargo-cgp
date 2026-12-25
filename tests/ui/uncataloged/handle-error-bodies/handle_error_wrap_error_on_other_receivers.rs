//! `.wrap_error()` on an `Option`, for another return type, on a generic source, on another
//! context's error, and twice.
//!
//! The tool words the first of the two chained calls as `[CGP-E082]`, which names `String`. It
//! keeps rustc's `E0308` for the others. The generic source and the error of `Other` are foreign
//! errors too, but the tool does not read the types of those two parameters.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E082

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn wrap_option(&self, port: Option<u16>) -> Result<u16, Error> {
    port.wrap_error("port")
}

#[cgp_fn]
#[handle_error]
pub fn wrap_in_wrong_function(&self, port: Result<u16, Error>) -> Option<u16> {
    port.wrap_error("port")
}

#[cgp_fn]
#[handle_error]
pub fn wrap_generic<Source>(&self, port: Result<u16, Source>) -> Result<u16, Error> {
    port.wrap_error("port")
}

#[cgp_fn]
#[handle_error]
pub fn wrap_other_context<Other: HasErrorType>(
    &self,
    port: Result<u16, Other::Error>,
) -> Result<u16, Error> {
    port.wrap_error("port")
}

#[cgp_fn]
#[handle_error]
pub fn wrap_nested(&self, port: Result<u16, String>) -> Result<u16, Error> {
    port.wrap_error("first").wrap_error("second")
}

fn main() {}
