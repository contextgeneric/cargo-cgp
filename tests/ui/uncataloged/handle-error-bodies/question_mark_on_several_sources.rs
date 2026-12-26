//! `?` on foreign errors in functions that declare another source, that source, or one on another
//! type.
//!
//! The help writes `.raise_error()?` where a bound by the trait that the function calls declares
//! the source, and names the type otherwise, as for `plain_declared`. It does not ask whose bound
//! it is, so it leaves the type out for `declared_on_other`, where `Other` can raise the source and
//! the context cannot. A source that is a type parameter keeps rustc's `E0277`, since the tool does
//! not read the type of the parameter `port`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080

use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error(String)]
pub fn other_declared(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<ParseIntError>)]
pub fn plain_declared(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn declared_on_other<Other: CanRaiseErrorWithContext<ParseIntError>>(
    &self,
    _other: &Other,
    raw: &str,
) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error(Source)]
pub fn generic_source<Source>(&self, port: Result<u16, Source>) -> Result<u16, Error> {
    Ok(port?)
}

#[cgp_fn]
#[handle_error(&'static str)]
pub fn borrowed_source(&self, port: Result<u16, &'static str>) -> Result<u16, Error> {
    Ok(port?)
}

fn main() {}
