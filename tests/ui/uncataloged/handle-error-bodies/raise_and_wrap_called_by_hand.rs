//! `#[cgp_fn]` bodies that call the raise and wrap traits by a path, without `#[handle_error]`.
//!
//! The tool takes the paths for the calls that the attribute writes, so its messages speak of
//! `.raise_error()` and `.wrap_error()`, which the bodies do not call. It reads the source from the
//! `match` around the call, and writes `E` for the call in a closure of `map_err`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081 CGP-E082

use cgp::prelude::*;

#[cgp_fn]
#[use_type(HasErrorType.Error)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    match raw.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(error) => Err(<Self as CanRaiseError<_>>::raise_error(error)),
    }
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
pub fn parse_level(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>()
        .map_err(|error| <Self as CanRaiseError<_>>::raise_error(error))
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanWrapError<String>)]
pub fn parse_size(&self, raw: &str) -> Result<u16, Error> {
    match raw.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(error) => Err(<Self as CanWrapError<String>>::wrap_error(
            error,
            String::new(),
        )),
    }
}

fn main() {}
