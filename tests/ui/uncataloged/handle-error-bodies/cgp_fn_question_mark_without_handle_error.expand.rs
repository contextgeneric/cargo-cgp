#![feature(prelude_import)]
//! A `#[cgp_fn]` body, without `#[handle_error]`, that applies `?` to a foreign error.
//!
//! `parse_port` imports the context's `Error` with `#[use_type]` and applies `?` to
//! `parse::<u16>()`, whose `ParseIntError` has no conversion into the abstract `Error`. The
//! function declares no raise bound for the source. rustc reports `E0277` on the `?`, naming the
//! generated `__Context__`. The tool rewords it as `[CGP-E080]`, with the help to raise it with
//! the typed `.raise_error::<ParseIntError>()?`, a magic method of `#[handle_error]`.
//!
//! CGP error class: none yet; a body mistake that `#[handle_error]` and its magic methods fix.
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
