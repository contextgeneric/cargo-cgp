#![feature(prelude_import)]
//! `?` on a foreign error inside a `#[handle_error]` body that does not declare the source.
//!
//! `parse_port` carries `#[handle_error]` without listing `ParseIntError`, and applies `?` to the
//! `Result<u16, ParseIntError>`. An untyped `.raise_error()` would fail here too, since nothing
//! declares the source. rustc reports `E0277` on the `?`, naming the generated `__Context__`. The
//! tool rewords it as `[CGP-E080]`, with the help to raise it with the typed
//! `.raise_error::<ParseIntError>()?`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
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
        let port = raw.parse::<u16>()?;
        Ok(port)
    }
}
fn main() {}
