#![feature(prelude_import)]
//! A user's own error type with its own entry under `open`, routed to an error backend's raise
//! provider and checked.
//!
//! `App` opens `ErrorRaiserComponent` and wires `@ErrorRaiserComponent.ConfigError` to
//! `RaiseBoxedStdError`, which raises a source with an `ErrorImplKind`. `ConfigError` derives only
//! `Debug`, so it lacks one. The check leads with the `[CGP-E132]` cause that `ConfigError` has no
//! error kind, through the redirect. A help implements `core::error::Error` for the type. A second
//! help routes `ConfigError` to a raiser that formats it through `Debug`, in its entry
//! `@ErrorRaiserComponent.ConfigError`. The backend comes from the `cgp-test-error-std` auxiliary
//! crate.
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
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ErrorRaiserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ErrorRaiserComponent),
    >: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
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
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ErrorRaiserComponent, PathCons<ConfigError, __Wildcard__>>>
for App {
    type Delegate = RaiseBoxedStdError;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ErrorRaiserComponent, PathCons<ConfigError, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    RaiseBoxedStdError: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<ConfigError, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ErrorRaiserComponent, ConfigError> for App {}
fn main() {}
