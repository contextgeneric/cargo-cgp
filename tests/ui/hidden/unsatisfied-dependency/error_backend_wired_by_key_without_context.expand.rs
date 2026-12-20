#![feature(prelude_import)]
//! An error backend wired by key in the v0.8.0 form, called through a `#[handle_error]` method.
//!
//! `App` wires `ErrorTypeProviderComponent: UseBoxedStdErrorType` and
//! `ErrorRaiserComponent: RaiseBoxedStdError`, and no `ErrorRaiserWithContextComponent`. That
//! wiring still compiles, and the context first fails where a call needs the raiser with a context,
//! here the `#[handle_error]` method `check_code`. Its impl requires
//! `CanRaiseErrorWithContext<FormattedArguments<'_>>`. The tool names the missing
//! `ErrorRaiserWithContextComponent`, with a help to wire it. The help names neither
//! `RaiseErrorWithoutContext` nor the backend's aggregate provider. The backend comes from the
//! `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};
///The trait for the `check_code` operation.
pub trait CheckCode: HasErrorType {
    ///The `check_code` operation.
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> CheckCode for __Context__
where
    Self: for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error> {
        if code == 0 {
            Ok(code)
        } else {
            Err(
                <Self as CanRaiseErrorWithContext<
                    _,
                >>::raise_error_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    FormattedArguments::new(format_args!("code {0}", code)),
                ),
            )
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
    let _ = App.check_code(1);
}
