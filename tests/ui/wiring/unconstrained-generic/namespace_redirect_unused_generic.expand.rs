#![feature(prelude_import)]
//! `cgp_namespace!` redirects with a generic parameter that the key does not use.
//!
//! The redirect of `GreeterComponent` never uses its `T`, so the help of its `[CGP-E019]` asks to
//! remove it. The path of `PricerComponent` uses its `T`, so that help points at the use. Neither
//! names the generated `RedirectLookup`, which the program does not write.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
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
    fn greet(__context__: &__Context__) {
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
    fn greet(__context__: &__Context__) {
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
pub trait CanPrice {
    fn price(&self);
}
impl<__Context__> CanPrice for __Context__
where
    __Context__: Pricer<__Context__>,
{
    fn price(&self) {
        <__Context__ as Pricer<__Context__>>::price(self)
    }
}
///Provider trait for [`CanPrice`]. A provider imports this trait's component key, [`PricerComponent`], beside it.
pub trait Pricer<__Context__>: IsProviderFor<PricerComponent, __Context__, ()> {
    fn price(__context__: &__Context__);
}
impl<__Provider__, __Context__> Pricer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<PricerComponent>
        + IsProviderFor<PricerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<PricerComponent>>::Delegate: Pricer<__Context__>,
{
    fn price(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            PricerComponent,
        >>::Delegate as Pricer<__Context__>>::price(__context__)
    }
}
///Component marker for [`CanPrice`].
pub struct PricerComponent;
impl<__Context__> Pricer<__Context__> for UseContext
where
    __Context__: CanPrice,
{
    fn price(__context__: &__Context__) {
        <__Context__ as CanPrice>::price(__context__)
    }
}
impl<__Context__> IsProviderFor<PricerComponent, __Context__, ()> for UseContext
where
    __Context__: CanPrice,
{}
impl<__Context__, __Components__, __Path__> Pricer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Pricer<__Context__>,
{
    fn price(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Pricer<__Context__>>::price(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PricerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PricerComponent, __Context__, ()> + Pricer<__Context__>,
{}
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__, T> AppNamespace<__Table__> for GreeterComponent {
    type Delegate = RedirectLookup<__Table__, Path!(@app.greeter)>;
}
impl<__Table__, T> AppNamespace<__Table__> for PricerComponent {
    type Delegate = RedirectLookup<__Table__, Path!(@app.T)>;
}
fn main() {}
