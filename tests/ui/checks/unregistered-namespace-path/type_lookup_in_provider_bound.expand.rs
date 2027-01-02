#![feature(prelude_import)]
//! A provider that looks an ordinary type up in a namespace, which has no entry for it.
//!
//! `u8` has an entry neither in `TypeTable`, whose entries are for types alone, nor in
//! `MixedTable`. The bound on the type is one that the provider writes, and an entry in the wiring
//! of the context does not meet it. So the tool states the bound as it is, with the chain that
//! leads to it, and offers no wiring.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: ShowImpl<__Context__, T>,
{
    fn show(&self, value: &T) -> String {
        <__Context__ as ShowImpl<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowImplComponent`], beside it.
pub trait ShowImpl<__Context__, T>: IsProviderFor<ShowImplComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> ShowImpl<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowImplComponent>
        + IsProviderFor<ShowImplComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowImplComponent,
    >>::Delegate: ShowImpl<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <<__Provider__ as DelegateComponent<
            ShowImplComponent,
        >>::Delegate as ShowImpl<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowImplComponent;
impl<__Context__, T> ShowImpl<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowImplComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> ShowImpl<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: ShowImpl<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as ShowImpl<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowImplComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowImplComponent, __Context__, (T)>
        + ShowImpl<__Context__, T>,
{}
pub struct First;
///Wiring table for the `TypeTable` namespace.
pub struct __TypeTableComponents;
///The `TypeTable` namespace's wiring table.
pub trait TypeTable<__Table__> {
    ///The provider table the `TypeTable` namespace delegates to.
    type Delegate;
}
impl<__Table__> TypeTable<__Table__> for String {
    type Delegate = First;
}
///Wiring table for the `MixedTable` namespace.
pub struct __MixedTableComponents;
///The `MixedTable` namespace's wiring table.
pub trait MixedTable<__Table__> {
    ///The provider table the `MixedTable` namespace delegates to.
    type Delegate;
}
impl<__Table__> MixedTable<__Table__> for ShowImplComponent {
    type Delegate = First;
}
impl<__Table__> MixedTable<__Table__> for String {
    type Delegate = First;
}
impl<__Context__, T> ShowImpl<__Context__, T> for ShowByType
where
    T: TypeTable<__Context__>,
{
    fn show(__context__: &__Context__, _value: &T) -> String {
        "a type of the table".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<ShowImplComponent, __Context__, (T)> for ShowByType
where
    T: TypeTable<__Context__>,
{}
///Provider `ShowByType` for [`ShowImpl`].
pub struct ShowByType;
impl<__Context__, T> ShowImpl<__Context__, T> for ShowByMixed
where
    T: MixedTable<__Context__>,
{
    fn show(__context__: &__Context__, _value: &T) -> String {
        "a type of the table".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<ShowImplComponent, __Context__, (T)> for ShowByMixed
where
    T: MixedTable<__Context__>,
{}
///Provider `ShowByMixed` for [`ShowImpl`].
pub struct ShowByMixed;
pub struct App;
impl DelegateComponent<ShowImplComponent> for App {
    type Delegate = ShowByType;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowImplComponent, __Context__, __Params__> for App
where
    ShowByType: IsProviderFor<ShowImplComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowImplComponent, String> for App {}
impl __CheckApp<ShowImplComponent, u8> for App {}
pub struct Shop;
impl DelegateComponent<ShowImplComponent> for Shop {
    type Delegate = ShowByMixed;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowImplComponent, __Context__, __Params__> for Shop
where
    ShowByMixed: IsProviderFor<ShowImplComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<ShowImplComponent, String> for Shop {}
impl __CheckShop<ShowImplComponent, u8> for Shop {}
fn main() {}
