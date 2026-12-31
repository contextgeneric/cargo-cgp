#![feature(prelude_import)]
//! Entries that bind a parameter their key does not use, by the kind of the parameter and of the
//! key.
//!
//! `App`'s parameter is a const, `Shop`'s key is a type, and in `Kiosk` and `Table` the parameter
//! is the provider itself. Each entry becomes one `[CGP-E019]`. A parameter alone is no provider
//! that a reader wrote, so the last two helps point at where the entry uses it.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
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
pub struct GreetWith<T>(pub PhantomData<T>);
impl<Context, T> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) -> String {
        "hi".to_owned()
    }
}
impl<Context, T> IsProviderFor<GreeterComponent, Context, ()> for GreetWith<T> {}
pub struct GreetTimes<const N: usize>;
impl<Context, const N: usize> Greeter<Context> for GreetTimes<N> {
    fn greet(_context: &Context) -> String {
        "hi".repeat(N)
    }
}
impl<Context, const N: usize> IsProviderFor<GreeterComponent, Context, ()>
for GreetTimes<N> {}
pub struct App;
impl<const N: usize> DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetTimes<N>;
}
impl<
    const N: usize,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetTimes<N>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Shop;
impl<T> DelegateComponent<String> for Shop {
    type Delegate = GreetWith<T>;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<String, __Context__, __Params__>
for Shop
where
    GreetWith<T>: IsProviderFor<String, __Context__, __Params__>,
{}
pub struct Kiosk;
impl<Provider> DelegateComponent<GreeterComponent> for Kiosk {
    type Delegate = Provider;
}
impl<
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Kiosk
where
    Provider: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
///Wiring table for the `Table` namespace.
pub struct __TableComponents;
///The `Table` namespace's wiring table.
pub trait Table<__Table__> {
    ///The provider table the `Table` namespace delegates to.
    type Delegate;
}
impl<__Table__, Provider> Table<__Table__> for GreeterComponent {
    type Delegate = Provider;
}
fn main() {}
