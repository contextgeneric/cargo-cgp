#![feature(prelude_import)]
//! A source error of another kind than its raiser takes.
//!
//! `RaiseUnimplemented` raises only a source whose `ErrorImplKind` is `IsUnimplemented`. `Failure`
//! implements `core::error::Error`, so its kind is `IsImplemented`. `Failure` has a kind, so the
//! tool names the mismatch of `Kind`, without the help for a source that has none.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::base::traits::ErrorImplKind;
use cgp::core::base::types::IsUnimplemented;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
impl<
    __Context__,
    Source: ErrorImplKind<Kind = IsUnimplemented>,
> ErrorRaiser<__Context__, Source> for RaiseUnimplemented
where
    __Context__: HasErrorType<Error = String>,
{
    fn raise_error(_source: Source) -> String {
        String::new()
    }
}
impl<
    __Context__,
    Source: ErrorImplKind<Kind = IsUnimplemented>,
> IsProviderFor<ErrorRaiserComponent, __Context__, (Source)> for RaiseUnimplemented
where
    __Context__: HasErrorType<Error = String>,
{}
///Provider `RaiseUnimplemented` for [`ErrorRaiser`].
pub struct RaiseUnimplemented;
pub struct Failure;
#[automatically_derived]
impl ::core::fmt::Debug for Failure {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Failure")
    }
}
impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("failure")
    }
}
impl core::error::Error for Failure {}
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
    type Delegate = RaiseUnimplemented;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RaiseUnimplemented: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ErrorRaiserComponent, Failure> for App {}
fn main() {}
