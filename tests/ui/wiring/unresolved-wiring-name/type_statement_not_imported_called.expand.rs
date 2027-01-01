#![feature(prelude_import)]
//! A call that needs the error type, whose `type` statement lacks the import of the short name.
//!
//! The output must show the error on `Error`, with the import that it lacks. `GreetHello` is
//! right, so a `[CGP-E020]` on the call would be false. The call also gives an overflow on the
//! type `Error` of `App`, which follows from the same name.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet: HasErrorType {
    fn greet(&self) -> Result<(), <Self as HasErrorType>::Error>;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: HasErrorType,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> Result<(), <Self as HasErrorType>::Error> {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanGreet,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello
where
    __Context__: HasErrorType,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        Ok(())
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello
where
    __Context__: HasErrorType,
{}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct App;
impl DelegateComponent<Error> for App
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for App
where
    UseType<String>: IsProviderFor<Error, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
fn main() {
    App.greet().unwrap();
}
