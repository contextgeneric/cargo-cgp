#![feature(prelude_import)]
//! `?` on a foreign error in a function nested in a `#[handle_error]` body.
//!
//! `#[handle_error]` does not rewrite nested items. The nested function sits in the impl of the
//! `#[cgp_fn]` and returns the abstract error of its own parameter, so the tool reports a
//! `[CGP-E080]` whose help names a magic method that does not exist there.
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
        fn parse<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
            let port = raw.parse::<u16>()?;
            Ok(port)
        }
        parse::<Self>(raw)
    }
}
fn main() {}
