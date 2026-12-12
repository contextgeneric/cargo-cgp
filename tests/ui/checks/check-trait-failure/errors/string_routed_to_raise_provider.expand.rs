#![feature(prelude_import)]
//! A `String` source routed to `cgp-error-std`'s raise provider, checked for `String`.
//!
//! The check reports the provider's unmet bound,
//! ``[CGP-E001] the trait bound `String: ErrorImplKind` is not satisfied``, over the chain from
//! `CanRaiseError<String>`, and so names a kind trait the user never wrote. `RaiseBoxedStdError`
//! raises any source with an `ErrorImplKind`: the kind trait's blanket impl covers the standard
//! errors, and `cgp` declares a kind for the formatted message of `#[handle_error]`, but `String`
//! lacks one. The fix routes `String` to `DisplayBoxedStdError` behind
//! `open ErrorRaiserComponent;`. The backend comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};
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
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ErrorRaiserComponent, String> for App {}
fn main() {}
