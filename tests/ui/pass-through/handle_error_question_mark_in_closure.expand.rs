#![feature(prelude_import)]
//! `?` on a foreign error inside a closure in a `#[handle_error]` body.
//!
//! The closure in `parse_all` returns `Result<u16, Error>` and applies `?` to a
//! `Result<u16, ParseIntError>`. rustc reports `E0277`, "`?` couldn't convert the error to
//! `<__Context__ as HasErrorType>::Error`". The `?` returns from the closure, whose signature the
//! tool does not read. The tool therefore keeps rustc's error.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
///The trait for the `parse_all` operation.
pub trait ParseAll: HasErrorType {
    ///The `parse_all` operation.
    fn parse_all(
        &self,
        raws: &[&str],
    ) -> Result<Vec<u16>, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseAll for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>,
    Self: HasErrorType,
{
    fn parse_all(
        &self,
        raws: &[&str],
    ) -> Result<Vec<u16>, <Self as HasErrorType>::Error> {
        raws.iter()
            .map(|raw| -> Result<u16, <Self as HasErrorType>::Error> {
                Ok(raw.parse::<u16>()?)
            })
            .collect()
    }
}
fn main() {}
