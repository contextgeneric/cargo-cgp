#![feature(prelude_import)]
//! Tables with `#[check_providers]` whose checks conflict in other ways than one repeated entry.
//!
//! Each mistake has one `[CGP-E015]`. An entry that is listed twice conflicts once for each
//! provider, and a provider that is named twice once for each entry. The second kind is told by its
//! two places in the attribute, and its help asks to name the provider once. The overlap in `Kiosk`
//! names its own entry and not the first of the table. That in `Booth` names the component alone,
//! since rustc's message has `(u8, u8)`, which no entry writes.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        __Context__::greet(self)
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
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        __Context__::greet(__context__)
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
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: T) -> String {
        __Context__::show(self, value)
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
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        __Context__::show(__context__, value)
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
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate::show(__context__, value)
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
pub struct ShowOne;
impl<__Context__> Greeter<__Context__> for ShowOne {
    fn greet(__context__: &__Context__) -> String {
        "one".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for ShowOne {}
impl<__Context__, T> Shower<__Context__, T> for ShowOne {
    fn show(__context__: &__Context__, _value: T) -> String {
        "one".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowOne {}
pub struct ShowTwo;
impl<__Context__> Greeter<__Context__> for ShowTwo {
    fn greet(__context__: &__Context__) -> String {
        "two".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for ShowTwo {}
impl<__Context__, T> Shower<__Context__, T> for ShowTwo {
    fn show(__context__: &__Context__, _value: T) -> String {
        "two".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowTwo {}
pub struct App;
trait __CheckApp<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckApp<GreeterComponent, App, ()> for ShowOne {}
impl __CheckApp<GreeterComponent, App, ()> for ShowTwo {}
impl __CheckApp<ShowerComponent, App, u8> for ShowOne {}
impl __CheckApp<ShowerComponent, App, u8> for ShowTwo {}
impl __CheckApp<ShowerComponent, App, u8> for ShowOne {}
impl __CheckApp<ShowerComponent, App, u8> for ShowTwo {}
pub struct Mall;
trait __CheckMall<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckMall<GreeterComponent, Mall, ()> for ShowOne {}
impl __CheckMall<GreeterComponent, Mall, ()> for ShowOne {}
impl __CheckMall<ShowerComponent, Mall, u8> for ShowOne {}
impl __CheckMall<ShowerComponent, Mall, u8> for ShowOne {}
pub struct Kiosk<T>(pub T);
trait __CheckKiosk<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl<T> __CheckKiosk<GreeterComponent, Kiosk<T>, ()> for ShowOne {}
impl<T> __CheckKiosk<ShowerComponent, Kiosk<T>, Vec<T>> for ShowOne {}
impl<T> __CheckKiosk<ShowerComponent, Kiosk<T>, u16> for ShowOne {}
impl<T> __CheckKiosk<ShowerComponent, Kiosk<T>, Vec<u8>> for ShowOne {}
pub struct Booth<T, U>(pub T, pub U);
trait __CheckBooth<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl<T, U> __CheckBooth<ShowerComponent, Booth<T, U>, u16> for ShowOne {}
impl<T, U> __CheckBooth<ShowerComponent, Booth<T, U>, (T, u8)> for ShowOne {}
impl<T, U> __CheckBooth<ShowerComponent, Booth<T, U>, (u8, U)> for ShowOne {}
pub struct Shop;
trait __CheckShop<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckShop<GreeterComponent, Shop, ()> for ShowOne {}
impl __CheckShop<GreeterComponent, Shop, ()> for ShowOne {}
fn main() {}
