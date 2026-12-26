#![feature(prelude_import)]
//! `?` on foreign errors whose source a bound by the other raise trait declares.
//!
//! A magic method calls `CanRaiseErrorWithContext` in a function with a receiver, and
//! `CanRaiseError` in one without. The bounds here are by the trait that the function does not
//! call. The tool takes them for declarations, so its helps call `.raise_error()` without a type,
//! which fails next.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
pub struct Misread<'a>(pub &'a str);
pub fn read(raw: &str) -> Result<u16, Misread<'_>> {
    Err(Misread(raw))
}
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: CanRaiseError<ParseIntError>,
    Self: HasErrorType,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `read_port` operation.
pub trait ReadPort: HasErrorType {
    ///The `read_port` operation.
    fn read_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ReadPort for __Context__
where
    Self: for<'a> CanRaiseError<Misread<'a>>,
    Self: HasErrorType,
{
    fn read_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(read(raw)?)
    }
}
///The trait for the `parse_plain` operation.
pub trait ParsePlain: HasErrorType {
    ///The `parse_plain` operation.
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePlain for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>,
    Self: HasErrorType,
{
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
fn main() {}
