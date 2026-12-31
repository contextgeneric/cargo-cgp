#![feature(prelude_import)]
//! Wiring entries written by hand as impls, whose bounds bind some of their parameters.
//!
//! A parameter on the right of an associated-type bound is bound once the bound's own types are. In
//! `Kiosk<T>`, `T` binds `I`, and `I` then binds `J`, whichever bound comes first, so the
//! `[CGP-E019]` names `U` alone. In `Shop`, nothing binds `T`, so `I` is not bound either, and both
//! are named. The entries of `Mall` and `Registry` have a parameter as their key, which has no
//! wording, so their errors stay as rustc wrote them.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Display;
use cgp::core::component::DelegateComponent;
use cgp::prelude::*;
pub struct First;
pub struct Pair<A, B>(pub A, pub B);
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
///Wiring table for the `TableA` namespace.
pub struct __TableAComponents;
///The `TableA` namespace's wiring table.
pub trait TableA<__Table__> {
    ///The provider table the `TableA` namespace delegates to.
    type Delegate;
}
impl<__Table__> TableA<__Table__> for String {
    type Delegate = First;
}
impl<__Table__> TableA<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
pub struct Kiosk<T>(pub T);
impl<T, I, J, U> DelegateComponent<GreeterComponent> for Kiosk<T>
where
    I: Iterator<Item = J>,
    T: Iterator<Item = I>,
{
    type Delegate = Pair<J, U>;
}
pub struct Shop;
impl<I, T> DelegateComponent<GreeterComponent> for Shop
where
    T: Iterator<Item = I>,
{
    type Delegate = Pair<I, I>;
}
pub struct Mall;
impl<Key: Display, T, Provider> DelegateComponent<Key> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
{
    type Delegate = Provider;
}
///Wiring table for the `Registry` namespace.
pub struct __RegistryComponents;
///The `Registry` namespace's wiring table.
pub trait Registry<__Table__> {
    ///The provider table the `Registry` namespace delegates to.
    type Delegate;
}
impl<__Table__> Registry<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<Key: Display, U, Components> Registry<Components> for Key {
    type Delegate = First;
}
fn main() {}
