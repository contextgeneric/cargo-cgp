#![feature(prelude_import)]
//! `.wrap_error()` on a `Result` whose error is a foreign type, in a `#[handle_error]` body.
//!
//! `.wrap_error` wraps an error that is already the context's abstract `Error`, but
//! `raw.parse::<u16>()` holds a `ParseIntError`. rustc reports `E0308`, "expected associated type,
//! found `ParseIntError`", and the tool passes it through. The fix raises and wraps the error in
//! one call, as `.raise_and_wrap_error::<ParseIntError>("parsing {raw}")`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>
        + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                        FormattedArguments::new(format_args!("parsing {0}", raw)),
                    ),
                )
            }
        }
    }
}
fn main() {}
