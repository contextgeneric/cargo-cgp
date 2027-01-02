#![feature(prelude_import)]
//! A key that is a generic type, `<T> Wrap<T>`, beside the specific key `Wrap<u64>`.
//!
//! The two entries overlap at `Wrap<u64>`, in a context's wiring and in a namespace, with the
//! generic entry written first or second. Each `[CGP-E011]` names both keys, and the parameter by
//! its name.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Wrap<T>(pub T);
pub struct First;
pub struct Second;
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
pub struct App;
impl<T> DelegateComponent<Wrap<T>> for App {
    type Delegate = First;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for App
where
    First: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
impl DelegateComponent<Wrap<u64>> for App {
    type Delegate = Second;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Wrap<u64>, __Context__, __Params__>
for App
where
    Second: IsProviderFor<Wrap<u64>, __Context__, __Params__>,
{}
pub struct Shop;
impl DelegateComponent<Wrap<u64>> for Shop {
    type Delegate = Second;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Wrap<u64>, __Context__, __Params__>
for Shop
where
    Second: IsProviderFor<Wrap<u64>, __Context__, __Params__>,
{}
impl<T> DelegateComponent<Wrap<T>> for Shop {
    type Delegate = First;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Wrap<T>, __Context__, __Params__>
for Shop
where
    First: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
///Wiring table for the `GenericFirst` namespace.
pub struct __GenericFirstComponents;
///The `GenericFirst` namespace's wiring table.
pub trait GenericFirst<__Table__> {
    ///The provider table the `GenericFirst` namespace delegates to.
    type Delegate;
}
impl<__Table__> GenericFirst<__Table__> for GreeterComponent {
    type Delegate = First;
}
impl<__Table__, T> GenericFirst<__Table__> for Wrap<T> {
    type Delegate = First;
}
impl<__Table__> GenericFirst<__Table__> for Wrap<u64> {
    type Delegate = Second;
}
///Wiring table for the `GenericLast` namespace.
pub struct __GenericLastComponents;
///The `GenericLast` namespace's wiring table.
pub trait GenericLast<__Table__> {
    ///The provider table the `GenericLast` namespace delegates to.
    type Delegate;
}
impl<__Table__> GenericLast<__Table__> for GreeterComponent {
    type Delegate = First;
}
impl<__Table__> GenericLast<__Table__> for Wrap<u64> {
    type Delegate = Second;
}
impl<__Table__, T> GenericLast<__Table__> for Wrap<T> {
    type Delegate = First;
}
fn main() {}
