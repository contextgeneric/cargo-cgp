#![feature(prelude_import)]
//! An entry listed twice whose check impl shares its place with the impls of other entries.
//!
//! The table of `App` lists `ShowerComponent: u8` twice, once in a list that also gives it
//! `String`, and both impls of the list stand on its first key. The compiler's message names the
//! entry in conflict, so the `[CGP-E015]` names `ShowerComponent: u8` and not the first check
//! there. One macro of the program's own writes the tables of `Shop` and `Mall`, so their second
//! impls share a place. The message names the context too, and each table gets its own report.
//!
//! CGP error class: mistake in a check table (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-tables.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: T) -> String {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: T) -> String;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> Shower<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
pub trait CanPrice<T> {
    fn price(&self, value: T) -> u64;
}
impl<__Context__, T> CanPrice<T> for __Context__
where
    __Context__: Pricer<__Context__, T>,
{
    fn price(&self, value: T) -> u64 {
        <__Context__ as Pricer<__Context__, T>>::price(self, value)
    }
}
///Provider trait for [`CanPrice`]. A provider imports this trait's component key, [`PricerComponent`], beside it.
pub trait Pricer<__Context__, T>: IsProviderFor<PricerComponent, __Context__, (T)> {
    fn price(__context__: &__Context__, value: T) -> u64;
}
impl<__Provider__, __Context__, T> Pricer<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<PricerComponent>
        + IsProviderFor<PricerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        PricerComponent,
    >>::Delegate: Pricer<__Context__, T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <<__Provider__ as DelegateComponent<
            PricerComponent,
        >>::Delegate as Pricer<__Context__, T>>::price(__context__, value)
    }
}
///Component marker for [`CanPrice`].
pub struct PricerComponent;
impl<__Context__, T> Pricer<__Context__, T> for UseContext
where
    __Context__: CanPrice<T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <__Context__ as CanPrice<T>>::price(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<PricerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanPrice<T>,
{}
impl<__Context__, T, __Components__, __Path__> Pricer<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Pricer<__Context__, T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Pricer<__Context__, T>>::price(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<PricerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<PricerComponent, __Context__, (T)>
        + Pricer<__Context__, T>,
{}
impl<__Context__, T> Shower<__Context__, T> for ShowNothing {
    fn show(__context__: &__Context__, _value: T) -> String {
        String::new()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNothing {}
///Provider `ShowNothing` for [`Shower`].
pub struct ShowNothing;
impl<__Context__, T> Pricer<__Context__, T> for PriceNothing {
    fn price(__context__: &__Context__, _value: T) -> u64 {
        0
    }
}
impl<__Context__, T> IsProviderFor<PricerComponent, __Context__, (T)> for PriceNothing {}
///Provider `PriceNothing` for [`Pricer`].
pub struct PriceNothing;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<PricerComponent> for App {
    type Delegate = PriceNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PricerComponent, __Context__, __Params__> for App
where
    PriceNothing: IsProviderFor<PricerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<ShowerComponent, String> for App {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<PricerComponent, String> for App {}
impl __CheckApp<PricerComponent, u8> for App {}
macro_rules! show_and_check {
    ($($context:ident),*) => {
        $(pub struct $context; delegate_components! { $context { ShowerComponent :
        ShowNothing, } } check_components! { $context { ShowerComponent : u8,
        ShowerComponent : u8, } })*
    };
}
pub struct Shop;
impl DelegateComponent<ShowerComponent> for Shop {
    type Delegate = ShowNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<ShowerComponent, u8> for Shop {}
impl __CheckShop<ShowerComponent, u8> for Shop {}
pub struct Mall;
impl DelegateComponent<ShowerComponent> for Mall {
    type Delegate = ShowNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Mall
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<ShowerComponent, u8> for Mall {}
impl __CheckMall<ShowerComponent, u8> for Mall {}
fn main() {}
