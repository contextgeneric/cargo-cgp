#![feature(prelude_import)]
//! An entry listed twice whose context or parameters hold a lifetime, a path, or a list of types.
//!
//! The `[CGP-E015]` prints each type as the compiler does, with its lifetimes, and with a list as
//! its macro: `&'static str`, `Borrowed<'a>`, `Life<'a>`, and `Product![u8, u16]`. A type that the
//! program writes by a path reads by its name.
//!
//! CGP error class: mistake in a check table (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-tables.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::types::Life;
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
impl<__Context__, T> Shower<__Context__, T> for ShowNothing {
    fn show(__context__: &__Context__, _value: T) -> String {
        String::new()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNothing {}
///Provider `ShowNothing` for [`Shower`].
pub struct ShowNothing;
pub trait CanRead<'a, T> {
    fn read(&self, value: &'a T) -> String;
}
impl<'a, __Context__, T> CanRead<'a, T> for __Context__
where
    __Context__: Reader<'a, __Context__, T>,
{
    fn read(&self, value: &'a T) -> String {
        <__Context__ as Reader<'a, __Context__, T>>::read(self, value)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
    T,
>: IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)> {
    fn read(__context__: &__Context__, value: &'a T) -> String;
}
impl<'a, __Provider__, __Context__, T> Reader<'a, __Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent>
        + IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent,
    >>::Delegate: Reader<'a, __Context__, T>,
{
    fn read(__context__: &__Context__, value: &'a T) -> String {
        <<__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate as Reader<'a, __Context__, T>>::read(__context__, value)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent;
impl<'a, __Context__, T> Reader<'a, __Context__, T> for UseContext
where
    __Context__: CanRead<'a, T>,
{
    fn read(__context__: &__Context__, value: &'a T) -> String {
        <__Context__ as CanRead<'a, T>>::read(__context__, value)
    }
}
impl<'a, __Context__, T> IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>
for UseContext
where
    __Context__: CanRead<'a, T>,
{}
impl<'a, __Context__, T, __Components__, __Path__> Reader<'a, __Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Reader<'a, __Context__, T>,
{
    fn read(__context__: &__Context__, value: &'a T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Reader<'a, __Context__, T>>::read(__context__, value)
    }
}
impl<
    'a,
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Reader<'a, __Context__, T>,
{}
impl<'a, __Context__, T> Reader<'a, __Context__, T> for ReadNothing {
    fn read(__context__: &__Context__, _value: &'a T) -> String {
        String::new()
    }
}
impl<'a, __Context__, T> IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>
for ReadNothing {}
///Provider `ReadNothing` for [`Reader`].
pub struct ReadNothing;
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
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, &'static str> for App {}
impl __CheckApp<ShowerComponent, &'static str> for App {}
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
impl __CheckShop<
    ShowerComponent,
    (std::collections::BTreeMap<u8, u8>, Product![u8, u16]),
> for Shop {}
impl __CheckShop<
    ShowerComponent,
    (std::collections::BTreeMap<u8, u8>, Product![u8, u16]),
> for Shop {}
pub struct Borrowed<'a>(pub &'a str);
impl<'a> DelegateComponent<ReaderComponent> for Borrowed<'a> {
    type Delegate = ReadNothing;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReaderComponent, __Context__, __Params__> for Borrowed<'a>
where
    ReadNothing: IsProviderFor<ReaderComponent, __Context__, __Params__>,
{}
trait __CheckBorrowed<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CheckBorrowed<ReaderComponent, (Life<'a>, u8)> for Borrowed<'a> {}
impl<'a> __CheckBorrowed<ReaderComponent, (Life<'a>, u8)> for Borrowed<'a> {}
fn main() {}
