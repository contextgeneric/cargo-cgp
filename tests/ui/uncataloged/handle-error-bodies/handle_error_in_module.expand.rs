#![feature(prelude_import)]
//! The three mistakes of a `#[handle_error]` body in a `#[cgp_module]`, one of them in a private
//! function.
//!
//! The module lowers its public and its private functions into two impls, and the tool knows both
//! as the module's.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod ports {
    ///The trait for the `ports` module.
    pub trait Ports: HasErrorType {
        ///The `raise` operation.
        fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
        ///The `wrap` operation.
        fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
    }
    impl<__Context__> Ports for __Context__
    where
        Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
        Self: HasErrorType,
    {
        fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
        fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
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
    ///The private functions of the `ports` module.
    trait __PortsPrivate: Ports + HasErrorType {
        ///The `question` operation.
        fn question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
    }
    impl<__Context__> __PortsPrivate for __Context__
    where
        Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
        Self: HasErrorType,
    {
        fn question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
            Ok(raw.parse::<u16>()?)
        }
    }
}
pub use ports::*;
fn main() {}
