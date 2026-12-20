#![feature(prelude_import)]
//! An untyped `.raise_error()` whose receiver comes from a closure, in a `#[handle_error]` body
//! that declares no source type.
//!
//! The receiver is the result of calling the local closure `parse`. rustc reports `E0277`, the
//! trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied, and the tool passes it
//! through. The fix is `#[handle_error(ParseIntError)]` or `.raise_error::<ParseIntError>()`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_level` operation.
pub trait ParseLevel: HasErrorType {
    ///The `parse_level` operation.
    fn parse_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseLevel for __Context__
where
    Self: HasErrorType,
{
    fn parse_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
        let parse = |text: &str| text.parse::<u32>();
        match parse(text) {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
fn main() {}
