#![feature(prelude_import)]
//! The three mistakes of a `#[handle_error]` body in `async` functions.
//!
//! The compiler makes a coroutine of the body of an `async` function, whose future gives the
//! `Result`. The tool reads that `Result`, and words the `?`, the untyped `.raise_error()`, and the
//! `.wrap_error()` on a foreign error as in any other function.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `question_port` operation.
pub trait QuestionPort: HasErrorType {
    ///The `question_port` operation.
    async fn question_port(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> QuestionPort for __Context__
where
    Self: HasErrorType,
{
    async fn question_port(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        let port = raw.parse::<u16>()?;
        Ok(port)
    }
}
///The trait for the `raise_port` operation.
pub trait RaisePort: HasErrorType {
    ///The `raise_port` operation.
    async fn raise_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> RaisePort for __Context__
where
    Self: HasErrorType,
{
    async fn raise_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
///The trait for the `wrap_port` operation.
pub trait WrapPort: HasErrorType {
    ///The `wrap_port` operation.
    async fn wrap_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> WrapPort for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    async fn wrap_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
    }
}
fn main() {}
