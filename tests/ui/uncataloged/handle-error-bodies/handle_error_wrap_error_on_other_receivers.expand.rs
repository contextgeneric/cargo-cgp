#![feature(prelude_import)]
//! `.wrap_error()` on an `Option`, for another return type, on a generic source, on another
//! context's error, and twice.
//!
//! The tool words the first of the two chained calls as `[CGP-E082]`, which names `String`. It
//! keeps rustc's `E0308` for the others. The generic source and the error of `Other` are foreign
//! errors too, but the tool does not read the types of those two parameters.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `wrap_option` operation.
pub trait WrapOption: HasErrorType {
    ///The `wrap_option` operation.
    fn wrap_option(
        &self,
        port: Option<u16>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> WrapOption for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_option(
        &self,
        port: Option<u16>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match port {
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
    }
}
///The trait for the `wrap_in_wrong_function` operation.
pub trait WrapInWrongFunction: HasErrorType {
    ///The `wrap_in_wrong_function` operation.
    fn wrap_in_wrong_function(
        &self,
        port: Result<u16, <Self as HasErrorType>::Error>,
    ) -> Option<u16>;
}
impl<__Context__> WrapInWrongFunction for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_in_wrong_function(
        &self,
        port: Result<u16, <Self as HasErrorType>::Error>,
    ) -> Option<u16> {
        match port {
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
    }
}
///The trait for the `wrap_generic` operation.
pub trait WrapGeneric<Source>: HasErrorType {
    ///The `wrap_generic` operation.
    fn wrap_generic(
        &self,
        port: Result<u16, Source>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__, Source> WrapGeneric<Source> for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_generic(
        &self,
        port: Result<u16, Source>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match port {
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
    }
}
///The trait for the `wrap_other_context` operation.
pub trait WrapOtherContext<Other: HasErrorType>: HasErrorType {
    ///The `wrap_other_context` operation.
    fn wrap_other_context(
        &self,
        port: Result<u16, Other::Error>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__, Other: HasErrorType> WrapOtherContext<Other> for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_other_context(
        &self,
        port: Result<u16, Other::Error>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match port {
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
    }
}
///The trait for the `wrap_nested` operation.
pub trait WrapNested: HasErrorType {
    ///The `wrap_nested` operation.
    fn wrap_nested(
        &self,
        port: Result<u16, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> WrapNested for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_nested(
        &self,
        port: Result<u16, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match match port {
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
                        FormattedArguments::new(format_args!("first")),
                    ),
                )
            }
        } {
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
                        FormattedArguments::new(format_args!("second")),
                    ),
                )
            }
        }
    }
}
fn main() {}
