#![feature(prelude_import)]
//! Hand-written `DelegateComponent` impls beside entries that `delegate_components!` writes.
//!
//! `App` wires `GreeterComponent` by hand and `FarewellComponent` by the macro, and `Other` wires
//! `GreeterComponent` by the macro. Neither macro entry gives `App` an `IsProviderFor` impl for
//! `GreeterComponent`, so its call is `[CGP-E128]`. So is the call on `Service<u16>`, which a
//! hand-written impl wires, where the macro wires `Service<u8>`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
use cgp::core::component::DelegateComponent;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
pub trait CanFarewell {
    fn farewell(&self) -> String;
}
impl<__Context__> CanFarewell for __Context__
where
    __Context__: Farewell<__Context__>,
{
    fn farewell(&self) -> String {
        <__Context__ as Farewell<__Context__>>::farewell(self)
    }
}
///Provider trait for [`CanFarewell`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
    fn farewell(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FarewellComponent>
        + IsProviderFor<FarewellComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FarewellComponent,
    >>::Delegate: Farewell<__Context__>,
{
    fn farewell(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate as Farewell<__Context__>>::farewell(__context__)
    }
}
///Component marker for [`CanFarewell`].
pub struct FarewellComponent;
impl<__Context__> Farewell<__Context__> for UseContext
where
    __Context__: CanFarewell,
{
    fn farewell(__context__: &__Context__) -> String {
        <__Context__ as CanFarewell>::farewell(__context__)
    }
}
impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
where
    __Context__: CanFarewell,
{}
impl<__Context__, __Components__, __Path__> Farewell<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
{
    fn farewell(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Farewell<__Context__>>::farewell(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FarewellComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
        + Farewell<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Farewell<__Context__> for SayBye {
    fn farewell(__context__: &__Context__) -> String {
        "bye".to_owned()
    }
}
impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for SayBye {}
///Provider `SayBye` for [`Farewell`].
pub struct SayBye;
pub struct Other;
impl DelegateComponent<GreeterComponent> for Other {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Other
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct App;
impl DelegateComponent<FarewellComponent> for App {
    type Delegate = SayBye;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FarewellComponent, __Context__, __Params__> for App
where
    SayBye: IsProviderFor<FarewellComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHello;
}
pub struct Service<T>(pub PhantomData<T>);
impl DelegateComponent<GreeterComponent> for Service<u8> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Service<u8>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Service<u16> {
    type Delegate = GreetHello;
}
fn main() {
    App.greet();
    Service::<u16>(PhantomData).greet();
}
