#![feature(prelude_import)]
//! Two untyped `.raise_error()` calls chained in one `#[handle_error]` body.
//!
//! `parse_level` raises a `ParseFloatError` and then a `ParseIntError`, each through an untyped
//! `.raise_error()`, and nothing declares either source. rustc reports an `E0277` on
//! `__Context__: CanRaiseErrorWithContext<_>` at each call. The detector reads a call's source from
//! the `match` that overlaps it, so the outer call could take the inner call's source. The tool
//! rewords both as `[CGP-E081]`, and each help names its own call's source: `ParseFloatError` for
//! the inner call, and `E` for the outer one, whose receiver the tool does not read through the
//! inner raise.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_level` operation.
pub trait ParseLevel: HasErrorType {
    ///The `parse_level` operation.
    fn parse_level(&self, raw: &str) -> Result<u8, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseLevel for __Context__
where
    Self: HasErrorType,
{
    fn parse_level(&self, raw: &str) -> Result<u8, <Self as HasErrorType>::Error> {
        let level = match match raw.parse::<f64>() {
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
        }?
            .to_string()
            .parse::<u8>()
        {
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
        }?;
        Ok(level)
    }
}
fn main() {}
