#![feature(prelude_import)]
//! An error type without an error kind, checked on contexts that wire the raiser in two ways.
//!
//! `Bare` wires `ErrorRaiserComponent` itself, and `Opened` wires `ConfigError` under an `open`
//! statement. Each block is `[CGP-E132]`, and its second `help` follows the context's own entry:
//! `Bare`'s replaces the bare entry, and `Opened`'s routes `ConfigError` to another raiser.
//! `Service<u8>` is wired as `Bare` is, and `Service<u16>` as `Opened` is. The second `help` for
//! `Service<u16>` tells the reader to replace an entry that only `Service<u8>` has. That is wrong:
//! the first entry on the struct `Service` is read, whatever its arguments.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};
pub struct ConfigError;
#[automatically_derived]
impl ::core::fmt::Debug for ConfigError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "ConfigError")
    }
}
pub struct Bare;
impl DelegateComponent<ErrorTypeProviderComponent> for Bare {
    type Delegate = UseBoxedStdErrorType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Bare
where
    UseBoxedStdErrorType: IsProviderFor<
        ErrorTypeProviderComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<ErrorRaiserComponent> for Bare {
    type Delegate = RaiseBoxedStdError;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for Bare
where
    RaiseBoxedStdError: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
pub struct Opened;
impl DelegateComponent<ErrorRaiserComponent> for Opened {
    type Delegate = RedirectLookup<Opened, Path!(@ErrorRaiserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for Opened
where
    RedirectLookup<
        Opened,
        Path!(@ErrorRaiserComponent),
    >: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for Opened {
    type Delegate = UseBoxedStdErrorType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Opened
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
for Opened {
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
> for Opened
where
    RaiseBoxedStdError: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<ConfigError, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Service<T>(pub PhantomData<T>);
impl DelegateComponent<ErrorTypeProviderComponent> for Service<u8> {
    type Delegate = UseBoxedStdErrorType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Service<u8>
where
    UseBoxedStdErrorType: IsProviderFor<
        ErrorTypeProviderComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<ErrorRaiserComponent> for Service<u8> {
    type Delegate = RaiseBoxedStdError;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for Service<u8>
where
    RaiseBoxedStdError: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserComponent> for Service<u16> {
    type Delegate = RedirectLookup<Service<u16>, Path!(@ErrorRaiserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for Service<u16>
where
    RedirectLookup<
        Service<u16>,
        Path!(@ErrorRaiserComponent),
    >: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for Service<u16> {
    type Delegate = UseBoxedStdErrorType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Service<u16>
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
for Service<u16> {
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
> for Service<u16>
where
    RaiseBoxedStdError: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<ConfigError, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckBare<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckBare<ErrorRaiserComponent, ConfigError> for Bare {}
trait __CheckOpened<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckOpened<ErrorRaiserComponent, ConfigError> for Opened {}
trait CheckBareService<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckBareService<ErrorRaiserComponent, ConfigError> for Service<u8> {}
trait CheckOpenedService<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckOpenedService<ErrorRaiserComponent, ConfigError> for Service<u16> {}
fn main() {}
