#![feature(prelude_import)]
//! Two calls of a macro that writes functions with the mistakes of a `#[handle_error]` body.
//!
//! Both functions of a kind stand at one place, in the macro's definition, and the tool reads the
//! first. So the errors on the `f64` functions name `ParseIntError` and `port_raise`, which belong
//! to the `u16` ones.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
macro_rules! parsers {
    ($question:ident, $raise:ident, $wrap:ident, $ty:ty) => {
        #[cgp_fn] #[handle_error] pub fn $question (& self, raw : & str) -> Result <$ty,
        Error > { Ok(raw.parse::<$ty > () ?) } #[cgp_fn] #[handle_error] pub fn $raise (&
        self, raw : & str) -> Result <$ty, Error > { raw.parse::<$ty > ().raise_error() }
        #[cgp_fn] #[handle_error] pub fn $wrap (& self, raw : & str) -> Result <$ty,
        Error > { raw.parse::<$ty > ().wrap_error("parsing") }
    };
}
///The trait for the `port_question` operation.
pub trait PortQuestion: HasErrorType {
    ///The `port_question` operation.
    fn port_question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> PortQuestion for __Context__
where
    Self: HasErrorType,
{
    fn port_question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `port_raise` operation.
pub trait PortRaise: HasErrorType {
    ///The `port_raise` operation.
    fn port_raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> PortRaise for __Context__
where
    Self: HasErrorType,
{
    fn port_raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
    }
}
///The trait for the `port_wrap` operation.
pub trait PortWrap: HasErrorType {
    ///The `port_wrap` operation.
    fn port_wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> PortWrap for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn port_wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
                        FormattedArguments::new(format_args!("parsing")),
                    ),
                )
            }
        }
    }
}
///The trait for the `scale_question` operation.
pub trait ScaleQuestion: HasErrorType {
    ///The `scale_question` operation.
    fn scale_question(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error>;
}
impl<__Context__> ScaleQuestion for __Context__
where
    Self: HasErrorType,
{
    fn scale_question(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<f64>()?)
    }
}
///The trait for the `scale_raise` operation.
pub trait ScaleRaise: HasErrorType {
    ///The `scale_raise` operation.
    fn scale_raise(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error>;
}
impl<__Context__> ScaleRaise for __Context__
where
    Self: HasErrorType,
{
    fn scale_raise(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error> {
        match raw.parse::<f64>() {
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
///The trait for the `scale_wrap` operation.
pub trait ScaleWrap: HasErrorType {
    ///The `scale_wrap` operation.
    fn scale_wrap(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error>;
}
impl<__Context__> ScaleWrap for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn scale_wrap(&self, raw: &str) -> Result<f64, <Self as HasErrorType>::Error> {
        match raw.parse::<f64>() {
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
                        FormattedArguments::new(format_args!("parsing")),
                    ),
                )
            }
        }
    }
}
fn main() {}
