#![feature(prelude_import)]
//! `?` on the result of a closure's call in a `#[handle_error]` body.
//!
//! The tool does not read the type of such a call, so it cannot name the foreign error, and keeps
//! rustc's `E0277`.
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
        let parse = |raw: &str| raw.parse::<u16>();
        Ok(parse(raw)?)
    }
}
fn main() {}
