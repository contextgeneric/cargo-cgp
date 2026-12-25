//! `?` on a foreign error in functions that return another abstract type, another context's error,
//! and a nested `Result`.
//!
//! The tool keeps rustc's `E0277` for the first and the last. It takes the `Error` of any type
//! parameter for the context's, so the `[CGP-E080]` on `parse_for_other` proposes a magic method
//! that raises the wrong error.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_type]
pub trait HasFaultType {
    type Fault;
}

#[cgp_fn]
#[use_type(HasFaultType.Fault)]
pub fn parse_with_fault(&self, raw: &str) -> Result<u16, Fault> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
pub fn parse_for_other<Other: HasErrorType>(
    &self,
    _other: &Other,
    raw: &str,
) -> Result<u16, Other::Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn parse_nested(&self, raw: &str) -> Result<Result<u16, Error>, String> {
    Ok(Ok(raw.parse::<u16>()?))
}

fn main() {}
