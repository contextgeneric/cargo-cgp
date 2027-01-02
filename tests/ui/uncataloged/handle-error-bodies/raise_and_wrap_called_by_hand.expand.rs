#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call the raise and wrap traits by a path, without `#[handle_error]`.
//!
//! The tool takes the paths for the calls that the attribute writes, so its messages speak of
//! `.raise_error()` and `.wrap_error()`, which the bodies do not call. It reads the source from the
//! `match` around the call, and writes `E` for the call in a closure of `map_err`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: HasErrorType,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Self as CanRaiseError<_>>::raise_error(error)),
        }
    }
}
///The trait for the `parse_level` operation.
pub trait ParseLevel: HasErrorType {
    ///The `parse_level` operation.
    fn parse_level(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseLevel for __Context__
where
    Self: HasErrorType,
{
    fn parse_level(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        raw.parse::<u16>()
            .map_err(|error| <Self as CanRaiseError<_>>::raise_error(error))
    }
}
///The trait for the `parse_size` operation.
pub trait ParseSize: HasErrorType {
    ///The `parse_size` operation.
    fn parse_size(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseSize for __Context__
where
    Self: CanWrapError<String>,
    Self: HasErrorType,
{
    fn parse_size(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => {
                Err(<Self as CanWrapError<String>>::wrap_error(error, String::new()))
            }
        }
    }
}
fn main() {}
