#![feature(prelude_import)]
//! A provider that writes its component's abstract type as `<Self as HasErrorType>::Error` in a
//! signature, without the import that its component requires.
//!
//! The `[CGP-E036]` names the import. rustc's other two errors have the same cause, so the tool
//! drops them: the type in the signature is not well-formed, and the method asks more than its
//! trait does. `GreetImported` has the import, and compiles.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        Ok(())
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Greeter<__Context__> for GreetImported
where
    __Context__: HasErrorType,
{
    fn greet(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        Ok(())
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetImported
where
    __Context__: HasErrorType,
{}
///Provider `GreetImported` for [`Greeter`].
pub struct GreetImported;
fn main() {}
