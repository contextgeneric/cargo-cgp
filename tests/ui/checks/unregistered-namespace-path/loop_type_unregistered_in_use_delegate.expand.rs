#![feature(prelude_import)]
//! The older form of a loop over registered types: a table for `UseDelegate`, whose keys are the
//! types themselves.
//!
//! `ShowTable` has an entry for each type in `DefaultImpls1<ShowerComponent>`, and none for `Item`.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T) -> u8;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) -> u8 {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> u8;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
impl<__Context__, T, __Components__, __Delegate__> Shower<__Context__, T>
for UseDelegate<__Components__>
where
    __Components__: DelegateComponent<(T), Delegate = __Delegate__>,
    __Delegate__: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> u8 {
        <__Delegate__ as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Delegate__,
> IsProviderFor<ShowerComponent, __Context__, (T)> for UseDelegate<__Components__>
where
    __Components__: DelegateComponent<(T), Delegate = __Delegate__>,
    __Delegate__: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
impl<__Context__> Shower<__Context__, u8> for ShowU8 {
    fn show(__context__: &__Context__, value: &u8) -> u8 {
        *value
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowU8 {}
///Provider `ShowU8` for [`Shower`].
pub struct ShowU8;
impl<__Components__> DefaultImpls1<ShowerComponent, __Components__> for u8 {
    type Delegate = ShowU8;
}
pub struct Item;
pub struct ShowTable;
impl<T, Provider> DelegateComponent<T> for ShowTable
where
    T: DefaultImpls1<ShowerComponent, ShowTable, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<T, __Context__, __Params__> for ShowTable
where
    T: DefaultImpls1<ShowerComponent, ShowTable, Delegate = Provider>,
    Provider: IsProviderFor<T, __Context__, __Params__>,
{}
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = UseDelegate<ShowTable>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    UseDelegate<ShowTable>: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<ShowerComponent, Item> for App {}
fn main() {}
