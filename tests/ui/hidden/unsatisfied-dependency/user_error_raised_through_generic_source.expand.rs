#![feature(prelude_import)]
//! A `#[handle_error]` function generic over its source error, called with a user's error type that
//! an error backend cannot raise.
//!
//! `load_value<E>` raises its `E`. `main` calls it with `Err::<u32, _>(ConfigError { line: 3 })`, a
//! generic constructor call, and `ConfigError` derives only `Debug`. The call-site anchor unifies
//! the constructor's argument with its input, so it types the argument as
//! `Result<u32, ConfigError>`. The block leads with the `[CGP-E132]` cause that `ConfigError` has
//! no error kind, through `CanRaiseErrorWithContext` and `RaiseBoxedStdError`. It gives the helps
//! of `user_error_routed_to_raise_provider`, which checks the same type. The backend comes from
//! the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};
pub struct ConfigError {
    pub line: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for ConfigError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(
            f,
            "ConfigError line",
            &&self.line,
        )
    }
}
///The trait for the `load_value` operation.
pub trait LoadValue<E>: HasErrorType {
    ///The `load_value` operation.
    fn load_value(
        &self,
        result: Result<u32, E>,
    ) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__, E> LoadValue<E> for __Context__
where
    Self: CanRaiseErrorWithContext<E>,
    Self: HasErrorType,
{
    fn load_value(
        &self,
        result: Result<u32, E>,
    ) -> Result<u32, <Self as HasErrorType>::Error> {
        match result {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        E,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
pub struct App;
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseBoxedStdErrorType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseBoxedStdErrorType: IsProviderFor<
        ErrorTypeProviderComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<ErrorRaiserWithContextComponent> for App {
    type Delegate = RaiseErrorWithoutContext;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserWithContextComponent, __Context__, __Params__> for App
where
    RaiseErrorWithoutContext: IsProviderFor<
        ErrorRaiserWithContextComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RaiseBoxedStdError;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RaiseBoxedStdError: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
fn main() {
    let _ = App.load_value(Err::<u32, _>(ConfigError { line: 3 }));
}
