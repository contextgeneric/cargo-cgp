#![feature(prelude_import)]
//! Untyped `.raise_and_wrap_error()` calls in an arm of the program's own `match`, after another
//! magic method, and in a function without a receiver.
//!
//! Each error is worded as one on `.raise_error()`, and typing the call as the help writes it would
//! lose the message. In `parse_scaled` the tool does not read the receiver, which a call with a
//! closure gives, so the help writes `E`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_scaled` operation.
pub trait ParseScaled: HasErrorType {
    ///The `parse_scaled` operation.
    fn parse_scaled(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseScaled for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_scaled(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            Ok(scale) => {
                match "1.5".parse::<f64>().map(|size| size * f64::from(scale)) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <Self as CanWrapErrorWithContext<
                                _,
                            >>::wrap_error_with_context(
                                ::core::borrow::Borrow::<Self>::borrow(&self),
                                <Self as CanRaiseErrorWithContext<
                                    _,
                                >>::raise_error_with_context(
                                    ::core::borrow::Borrow::<Self>::borrow(&self),
                                    __error__,
                                ),
                                FormattedArguments::new(format_args!("scale {0}", scale)),
                            ),
                        )
                    }
                }
            }
            Err(_) => Ok(0.0),
        }
    }
}
///The trait for the `parse_twice` operation.
pub trait ParseTwice: HasErrorType {
    ///The `parse_twice` operation.
    fn parse_twice(&self, raw: &str) -> Result<char, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseTwice for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_twice(&self, raw: &str) -> Result<char, <Self as HasErrorType>::Error> {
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
        }?;
        match raw.parse::<char>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        <Self as CanRaiseErrorWithContext<
                            _,
                        >>::raise_error_with_context(
                            ::core::borrow::Borrow::<Self>::borrow(&self),
                            __error__,
                        ),
                        FormattedArguments::new(format_args!("a character")),
                    ),
                )
            }
        }
    }
}
///The trait for the `parse_plain` operation.
pub trait ParsePlain: HasErrorType {
    ///The `parse_plain` operation.
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePlain for __Context__
where
    Self: for<'__message> CanWrapError<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapError<
                        _,
                    >>::wrap_error(
                        <Self as CanRaiseError<_>>::raise_error(__error__),
                        FormattedArguments::new(format_args!("port {0}", raw)),
                    ),
                )
            }
        }
    }
}
fn main() {}
