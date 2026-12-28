#![feature(prelude_import)]
//! Checks without parameters in several tables that one macro of the program writes.
//!
//! Every table's entry has the place of the key in the macro, so the checks of two contexts stand
//! there. The compiler's message names the context whose check fails, and each `[CGP-E060]` is
//! about that one. `App` and `Shop` both fail, and each has its report. Of `Mall` and `Stall`,
//! `Stall` alone fails.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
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
    fn show(__context__: &__Context__, value: &T) {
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
    fn show(__context__: &__Context__, value: &T) {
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
impl<__Context__> Shower<__Context__, u8> for ShowByte {
    fn show(__context__: &__Context__, _value: &u8) {}
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowByte {}
///Provider `ShowByte` for [`Shower`].
pub struct ShowByte;
impl<__Context__> Shower<__Context__, String> for ShowText {
    fn show(__context__: &__Context__, _value: &String) {}
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (String)> for ShowText {}
///Provider `ShowText` for [`Shower`].
pub struct ShowText;
impl<__Context__, T> Shower<__Context__, T> for ShowAny {
    fn show(__context__: &__Context__, _value: &T) {}
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowAny {}
///Provider `ShowAny` for [`Shower`].
pub struct ShowAny;
macro_rules! show_both {
    ($($context:ident : $provider:ident),*) => {
        $(pub struct $context; delegate_components! { $context { ShowerComponent :
        $provider, } } check_components! { $context { ShowerComponent, } })*
    };
}
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowByte;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowByte: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, ()> for App {}
pub struct Shop;
impl DelegateComponent<ShowerComponent> for Shop {
    type Delegate = ShowText;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
where
    ShowText: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<ShowerComponent, ()> for Shop {}
macro_rules! show_generic {
    ($($context:ident < T >: $provider:ident),*) => {
        $(pub struct $context < T > (pub T); delegate_components! { < T > $context < T >
        { ShowerComponent : $provider, } } check_components! { < T > $context < T > {
        ShowerComponent, } })*
    };
}
pub struct Mall<T>(pub T);
impl<T> DelegateComponent<ShowerComponent> for Mall<T> {
    type Delegate = ShowAny;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Mall<T>
where
    ShowAny: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> __CheckMall<ShowerComponent, ()> for Mall<T> {}
pub struct Stall<T>(pub T);
impl<T> DelegateComponent<ShowerComponent> for Stall<T> {
    type Delegate = ShowByte;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Stall<T>
where
    ShowByte: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckStall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> __CheckStall<ShowerComponent, ()> for Stall<T> {}
fn main() {}
