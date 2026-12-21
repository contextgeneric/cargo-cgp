#![feature(prelude_import)]
//! A user's own error type raised through an error backend's aggregate provider in
//! `DefaultNamespace`, and checked.
//!
//! `App` joins `DefaultNamespace` and wires `@cgp.core.error` to `UseBoxedStdError`, whose raiser
//! raises a source with an `ErrorImplKind`. `ConfigError` derives only `Debug`, so it lacks one.
//! The check leads with the `[CGP-E132]` cause that `ConfigError` has no error kind. A help
//! implements `core::error::Error` for the type. No help routes it, since the namespace's wiring
//! has no entry of the raiser's key for the help to rewrite. The backend comes from the
//! `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorRaiserComponent;
use cgp::prelude::*;
use cgp_test_error_std::UseBoxedStdError;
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
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
    >,
> for App {
    type Delegate = UseBoxedStdError;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
    >,
    __Context__,
    __Params__,
> for App
where
    UseBoxedStdError: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
        >,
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
