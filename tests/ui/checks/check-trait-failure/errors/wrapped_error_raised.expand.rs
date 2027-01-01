#![feature(prelude_import)]
//! An error raiser that takes a type which implements `Error` only when the type in it does.
//!
//! `RaiseByKind` needs the kind of its source, and `App` wires it for every source. `Traced<E>`
//! implements `Error` where `E: Error`, and `ConfigError` does not implement it. So the source
//! `Traced<ConfigError>` has no kind. The `help` is about another raiser for the source. No
//! `help` asks for an impl of `Error` for it, since that impl would conflict with the one of
//! `Traced<E>`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::error::Error;
use core::fmt;
use cgp::core::base::traits::ErrorImplKind;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
impl<__Context__, E: ErrorImplKind> ErrorRaiser<__Context__, E> for RaiseByKind
where
    __Context__: HasErrorType<Error = String>,
{
    fn raise_error(_error: E) -> String {
        String::new()
    }
}
impl<__Context__, E: ErrorImplKind> IsProviderFor<ErrorRaiserComponent, __Context__, (E)>
for RaiseByKind
where
    __Context__: HasErrorType<Error = String>,
{}
///Provider `RaiseByKind` for [`ErrorRaiser`].
pub struct RaiseByKind;
pub struct Traced<E>(pub E);
#[automatically_derived]
impl<E: ::core::fmt::Debug> ::core::fmt::Debug for Traced<E> {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "Traced", &&self.0)
    }
}
impl<E> fmt::Display for Traced<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("traced")
    }
}
impl<E: Error> Error for Traced<E> {}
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
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RaiseByKind;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RaiseByKind: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ErrorRaiserComponent, Traced<ConfigError>> for App {}
fn main() {}
