#![feature(prelude_import)]
//! The same mistake in two check tables, for each kind of mistake that a table can hold.
//!
//! Each table gets its own error, although the two read alike: a type that is no component's key
//! (`[CGP-E062]`), an entry without parameters (`[CGP-E060]`), and an entry that is listed twice
//! (`[CGP-E015]`). So do two contexts of one name. Inside one table, a wrong key gives an error for
//! each of its parameters, and a provider that is named three times gives two. One report is left
//! of each mistake there.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) -> String {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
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
    fn show(__context__: &__Context__, value: &T) -> String {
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
    fn show(__context__: &__Context__, value: &T) -> String {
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
    fn show(__context__: &__Context__, value: &u8) -> String {
        value.to_string()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowByte {}
///Provider `ShowByte` for [`Shower`].
pub struct ShowByte;
pub struct NotAKey;
pub struct App;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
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
mod first {
    use super::*;
    pub struct Shop;
    impl DelegateComponent<ShowerComponent> for Shop {
        type Delegate = ShowByte;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
    where
        ShowByte: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    trait __CheckApp<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckApp<NotAKey, u8> for App {}
    impl __CheckApp<NotAKey, u16> for App {}
    impl __CheckApp<ShowerComponent, ()> for App {}
    trait __CheckShop<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckShop<ShowerComponent, ()> for Shop {}
    trait CheckRepeated<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl CheckRepeated<GreeterComponent, ()> for App {}
    impl CheckRepeated<GreeterComponent, ()> for App {}
}
mod second {
    use super::*;
    pub struct Shop;
    impl DelegateComponent<ShowerComponent> for Shop {
        type Delegate = ShowByte;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
    where
        ShowByte: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    trait __CheckApp<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckApp<NotAKey, u8> for App {}
    impl __CheckApp<NotAKey, u16> for App {}
    impl __CheckApp<ShowerComponent, ()> for App {}
    trait __CheckShop<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckShop<ShowerComponent, ()> for Shop {}
    trait CheckRepeated<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl CheckRepeated<GreeterComponent, ()> for App {}
    impl CheckRepeated<GreeterComponent, ()> for App {}
}
trait __CheckApp<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckApp<GreeterComponent, App, ()> for GreetHello {}
impl __CheckApp<GreeterComponent, App, ()> for GreetHello {}
impl __CheckApp<GreeterComponent, App, ()> for GreetHello {}
fn main() {}
