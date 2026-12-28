#![feature(prelude_import)]
//! Providers that call an undeclared trait on the context, while another parameter has a bound by
//! it.
//!
//! `GreetBoth` calls it as a method and `GreetByPath` by a path. `total` declares `CanPrice<u16>`
//! for its `Shop`, and needs `CanPrice<u8>` for the context. Each call on the context gets a
//! `[CGP-E030]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u32;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u32 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
pub trait CanHost<Guest> {
    fn host(&self, guest: &Guest) -> u32;
}
impl<__Context__, Guest> CanHost<Guest> for __Context__
where
    __Context__: Host<__Context__, Guest>,
{
    fn host(&self, guest: &Guest) -> u32 {
        <__Context__ as Host<__Context__, Guest>>::host(self, guest)
    }
}
///Provider trait for [`CanHost`]. A provider imports this trait's component key, [`HostComponent`], beside it.
pub trait Host<__Context__, Guest>: IsProviderFor<HostComponent, __Context__, (Guest)> {
    fn host(__context__: &__Context__, guest: &Guest) -> u32;
}
impl<__Provider__, __Context__, Guest> Host<__Context__, Guest> for __Provider__
where
    __Provider__: DelegateComponent<HostComponent>
        + IsProviderFor<HostComponent, __Context__, (Guest)>,
    <__Provider__ as DelegateComponent<
        HostComponent,
    >>::Delegate: Host<__Context__, Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <<__Provider__ as DelegateComponent<
            HostComponent,
        >>::Delegate as Host<__Context__, Guest>>::host(__context__, guest)
    }
}
///Component marker for [`CanHost`].
pub struct HostComponent;
impl<__Context__, Guest> Host<__Context__, Guest> for UseContext
where
    __Context__: CanHost<Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <__Context__ as CanHost<Guest>>::host(__context__, guest)
    }
}
impl<__Context__, Guest> IsProviderFor<HostComponent, __Context__, (Guest)>
for UseContext
where
    __Context__: CanHost<Guest>,
{}
impl<__Context__, Guest, __Components__, __Path__> Host<__Context__, Guest>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Guest)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Guest)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
    >>::Delegate: Host<__Context__, Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
        >>::Delegate as Host<__Context__, Guest>>::host(__context__, guest)
    }
}
impl<
    __Context__,
    Guest,
    __Components__,
    __Path__,
> IsProviderFor<HostComponent, __Context__, (Guest)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Guest)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Guest)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
    >>::Delegate: IsProviderFor<HostComponent, __Context__, (Guest)>
        + Host<__Context__, Guest>,
{}
impl<__Context__, Guest> Host<__Context__, Guest> for GreetBoth
where
    Guest: CanGreet,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        guest.greet() + __context__.greet()
    }
}
impl<__Context__, Guest> IsProviderFor<HostComponent, __Context__, (Guest)> for GreetBoth
where
    Guest: CanGreet,
{}
///Provider `GreetBoth` for [`Host`].
pub struct GreetBoth;
impl<__Context__, Guest> Host<__Context__, Guest> for GreetByPath
where
    Guest: CanGreet,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        guest.greet() + __Context__::greet(__context__)
    }
}
impl<__Context__, Guest> IsProviderFor<HostComponent, __Context__, (Guest)>
for GreetByPath
where
    Guest: CanGreet,
{}
///Provider `GreetByPath` for [`Host`].
pub struct GreetByPath;
pub trait CanPrice<Item> {
    fn price(&self, item: Item) -> u32;
}
impl<__Context__, Item> CanPrice<Item> for __Context__
where
    __Context__: Pricer<__Context__, Item>,
{
    fn price(&self, item: Item) -> u32 {
        <__Context__ as Pricer<__Context__, Item>>::price(self, item)
    }
}
///Provider trait for [`CanPrice`]. A provider imports this trait's component key, [`PricerComponent`], beside it.
pub trait Pricer<
    __Context__,
    Item,
>: IsProviderFor<PricerComponent, __Context__, (Item)> {
    fn price(__context__: &__Context__, item: Item) -> u32;
}
impl<__Provider__, __Context__, Item> Pricer<__Context__, Item> for __Provider__
where
    __Provider__: DelegateComponent<PricerComponent>
        + IsProviderFor<PricerComponent, __Context__, (Item)>,
    <__Provider__ as DelegateComponent<
        PricerComponent,
    >>::Delegate: Pricer<__Context__, Item>,
{
    fn price(__context__: &__Context__, item: Item) -> u32 {
        <<__Provider__ as DelegateComponent<
            PricerComponent,
        >>::Delegate as Pricer<__Context__, Item>>::price(__context__, item)
    }
}
///Component marker for [`CanPrice`].
pub struct PricerComponent;
impl<__Context__, Item> Pricer<__Context__, Item> for UseContext
where
    __Context__: CanPrice<Item>,
{
    fn price(__context__: &__Context__, item: Item) -> u32 {
        <__Context__ as CanPrice<Item>>::price(__context__, item)
    }
}
impl<__Context__, Item> IsProviderFor<PricerComponent, __Context__, (Item)>
for UseContext
where
    __Context__: CanPrice<Item>,
{}
impl<__Context__, Item, __Components__, __Path__> Pricer<__Context__, Item>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: Pricer<__Context__, Item>,
{
    fn price(__context__: &__Context__, item: Item) -> u32 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Item)>>::Output,
        >>::Delegate as Pricer<__Context__, Item>>::price(__context__, item)
    }
}
impl<
    __Context__,
    Item,
    __Components__,
    __Path__,
> IsProviderFor<PricerComponent, __Context__, (Item)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: IsProviderFor<PricerComponent, __Context__, (Item)>
        + Pricer<__Context__, Item>,
{}
///The trait for the `total` operation.
pub trait Total<Shop> {
    ///The `total` operation.
    fn total(&self, shop: &Shop) -> u32;
}
impl<__Context__, Shop> Total<Shop> for __Context__
where
    Shop: CanPrice<u16>,
{
    fn total(&self, shop: &Shop) -> u32 {
        shop.price(2u16) + self.price(1u8)
    }
}
fn main() {}
