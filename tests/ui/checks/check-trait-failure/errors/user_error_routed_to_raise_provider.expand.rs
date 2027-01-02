#![feature(prelude_import)]
//! A user's own error type that implements neither `Error` nor `Display`, routed to an error
//! backend's raise provider and checked.
//!
//! `ConfigError` derives only `Debug`. `RaiseBoxedStdError` raises a source with an
//! `ErrorImplKind`, which every `core::error::Error` type has. `ConfigError` lacks one. The check
//! leads with the `[CGP-E132]` cause that `ConfigError` has no error kind, since it does not
//! implement `core::error::Error`, over the chain from `CanRaiseError<ConfigError>`. The program
//! owns the type, so a help implements `core::error::Error` for it. A second help replaces the bare
//! `ErrorRaiserComponent` entry with `open` and per-type entries, with `ConfigError` routed to a
//! raiser that formats it through `Debug`, since a bare key beside `open` conflicts. The backend
//! comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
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
impl __CheckApp<ErrorRaiserComponent, ConfigError> for App {}
fn main() {}
