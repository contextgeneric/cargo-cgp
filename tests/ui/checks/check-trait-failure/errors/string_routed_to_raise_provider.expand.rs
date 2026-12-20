#![feature(prelude_import)]
//! A `String` source routed to `cgp-error-std`'s raise provider, checked for `String`.
//!
//! `RaiseBoxedStdError` raises any source with an `ErrorImplKind`: the kind trait's blanket impl
//! covers the standard errors, and `cgp` declares a kind for the formatted message of
//! `#[handle_error]`, but `String` lacks one. The check leads with the `[CGP-E132]` cause that
//! `String` has no error kind, since it does not implement `core::error::Error`, over the chain
//! from `CanRaiseError<String>`. `String` is a foreign type, so no help implements the
//! trait for it. The help replaces the bare `ErrorRaiserComponent` entry with `open` and per-type
//! entries, with `String` routed to a raiser that formats it through `Display`. The backend comes
//! from the `cgp-test-error-std` auxiliary crate.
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
