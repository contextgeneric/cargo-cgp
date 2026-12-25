#![feature(prelude_import)]
//! The three mistakes of a `#[handle_error]` body in functions without a receiver.
//!
//! The magic methods of such a function call `CanRaiseError` and `CanWrapError`, where those of a
//! method call the traits with a context. The tool words each mistake as in a method, and reads the
//! declared source of `question` from its `CanRaiseError` bound.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
///The trait for the `question` operation.
pub trait Question: HasErrorType {
    ///The `question` operation.
    fn question(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Question for __Context__
where
    Self: CanRaiseError<ParseIntError>,
    Self: HasErrorType,
{
    fn question(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `raise` operation.
pub trait Raise: HasErrorType {
    ///The `raise` operation.
    fn raise(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Raise for __Context__
where
    Self: HasErrorType,
{
    fn raise(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseError<_>>::raise_error(__error__),
                )
            }
        }
    }
}
///The trait for the `wrap` operation.
pub trait Wrap: HasErrorType {
    ///The `wrap` operation.
    fn wrap(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Wrap for __Context__
where
    Self: for<'__message> CanWrapError<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapError<
                        _,
                    >>::wrap_error(
                        __error__,
                        FormattedArguments::new(format_args!("port")),
                    ),
                )
            }
        }
    }
}
fn main() {}
