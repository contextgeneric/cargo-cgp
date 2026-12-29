#![feature(prelude_import)]
//! A call for a type that no provider registers, on a context whose provider takes its entries from
//! a loop over the registered types.
//!
//! The table of `ShowDefaults` has an entry for each type in `DefaultImpls1<ShowerComponent>`, and
//! none for `Item`. A program that only calls the component reaches the same gap as a check does.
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
pub struct ShowDefaults;
impl DelegateComponent<ShowerComponent> for ShowDefaults {
    type Delegate = RedirectLookup<ShowDefaults, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for ShowDefaults
where
    RedirectLookup<
        ShowDefaults,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<ShowerComponent, PathCons<T, __Wildcard__>>>
for ShowDefaults
where
    T: DefaultImpls1<ShowerComponent, ShowDefaults, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
    __Context__,
    __Params__,
> for ShowDefaults
where
    T: DefaultImpls1<ShowerComponent, ShowDefaults, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowDefaults;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowDefaults: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
fn main() {
    App.show(&Item);
}
