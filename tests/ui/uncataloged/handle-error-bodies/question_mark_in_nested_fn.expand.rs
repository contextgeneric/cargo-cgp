#![feature(prelude_import)]
//! `?` on a foreign error in a function nested in a `#[handle_error]` body.
//!
//! `#[handle_error]` does not rewrite nested items, so the nested function has no magic methods. It
//! returns the abstract error of its own parameter. The tool keeps rustc's `E0277`, whose help
//! bounds that error.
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
        fn parse<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
            let port = raw.parse::<u16>()?;
            Ok(port)
        }
        parse::<Self>(raw)
    }
}
fn main() {}
