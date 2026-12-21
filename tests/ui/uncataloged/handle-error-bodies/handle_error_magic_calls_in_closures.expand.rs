#![feature(prelude_import)]
//! Magic methods of a `#[handle_error]` body called inside a closure in that body.
//!
//! `parse_all` calls an untyped `.raise_error()` inside a closure, and nothing declares the source
//! type. rustc reports `E0277` on `__Context__: CanRaiseErrorWithContext<_>`. The tool rewords it
//! as `[CGP-E081]`, which names `parse_all`, the function whose attribute lists the sources. The
//! closure's parameter `raw` has no written type, so the tool does not read the receiver. The help
//! therefore writes the source as `E`. `wrap_all` calls `.wrap_error()` on a foreign error inside
//! such a closure. The tool keeps rustc's `E0308` there, since it does not read that receiver's
//! type either.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
    Self: HasErrorType,
{
    fn parse_all(
        &self,
        raws: &[&str],
    ) -> Result<Vec<u16>, <Self as HasErrorType>::Error> {
        raws.iter()
            .map(|raw| -> Result<u16, <Self as HasErrorType>::Error> {
                match raw.parse::<u16>() {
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
            })
            .collect()
    }
}
///The trait for the `wrap_all` operation.
pub trait WrapAll: HasErrorType {
    ///The `wrap_all` operation.
    fn wrap_all(&self, raws: &[&str]) -> Result<Vec<u16>, <Self as HasErrorType>::Error>;
}
impl<__Context__> WrapAll for __Context__
where
    Self: CanRaiseErrorWithContext<core::num::ParseIntError>
        + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_all(
        &self,
        raws: &[&str],
    ) -> Result<Vec<u16>, <Self as HasErrorType>::Error> {
        raws.iter()
            .map(|raw| -> Result<u16, <Self as HasErrorType>::Error> {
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
                                FormattedArguments::new(format_args!("port")),
                            ),
                        )
                    }
                }
            })
            .collect()
    }
}
fn main() {}
