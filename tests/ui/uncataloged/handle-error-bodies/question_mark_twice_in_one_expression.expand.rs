#![feature(prelude_import)]
//! Several `?` on foreign errors in one expression, two of them on one value.
//!
//! The tool finds the `?` that ends at the caret, so each `[CGP-E080]` names the error of its own.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::num::ParseFloatError;
use cgp::prelude::*;
///The trait for the `parse_pair` operation.
pub trait ParsePair: HasErrorType {
    ///The `parse_pair` operation.
    fn parse_pair(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePair for __Context__
where
    Self: HasErrorType,
{
    fn parse_pair(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error> {
        let level = f64::from(raw.parse::<u16>()?) + raw.parse::<f64>()?;
        Ok(level)
    }
}
///The trait for the `parse_twice` operation.
pub trait ParseTwice: HasErrorType {
    ///The `parse_twice` operation.
    fn parse_twice(
        &self,
        raw: Result<Result<u16, ParseFloatError>, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseTwice for __Context__
where
    Self: HasErrorType,
{
    fn parse_twice(
        &self,
        raw: Result<Result<u16, ParseFloatError>, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw??)
    }
}
fn main() {}
