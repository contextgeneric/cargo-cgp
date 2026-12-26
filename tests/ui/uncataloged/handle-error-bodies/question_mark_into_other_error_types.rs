//! `?` on a foreign error in functions that return another abstract type, another context's error,
//! and a nested `Result`.
//!
//! `.raise_error()` raises the error of the function's own context, which none of the three
//! returns. So the tool keeps rustc's `E0277`, which names the type that each one returns.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: none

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
