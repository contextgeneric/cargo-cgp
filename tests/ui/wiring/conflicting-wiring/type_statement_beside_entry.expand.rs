#![feature(prelude_import)]
//! Two bindings of one abstract type, by a `type` statement and in another way.
//!
//! `Both` binds the error type by the key's short name, and wires the key itself below it.
//! `Joined` joins `DefaultNamespace`, which redirects the key to a path, so the plain statement
//! wires a key that is taken.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::error::error_type_provider::Error;
use cgp::prelude::*;
pub struct AppError;
pub struct Both;
impl DelegateComponent<Error> for Both
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for Both
where
    UseType<AppError>: IsProviderFor<Error, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for Both {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Both
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
pub struct Joined;
impl<__Key__, __Value__> DelegateComponent<__Key__> for Joined
where
    __Key__: DefaultNamespace<Joined, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for Joined
where
    __Key__: DefaultNamespace<Joined, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl DelegateComponent<Error> for Joined
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for Joined
where
    UseType<AppError>: IsProviderFor<Error, __Context__, __Params__>,
{}
fn main() {}
