#![feature(prelude_import)]
//! `Self::Error` without its import in more places outside a method: the header of a provider, a
//! bound on a provider's parameter, a constant, the `where` clause and the `#[uses]` of a
//! `#[cgp_fn]`, and a component's `where` clause and associated type.
//!
//! Each definition gets one `[CGP-E035]`. The component gets two, since its `where` clause is found
//! in the impl that the macro copies it into, and the bound of its type in the trait.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanLoad<Item> {
    const LIMIT: Option<u8>;
    fn load(&self);
}
impl<__Context__, Item> CanLoad<Item> for __Context__
where
    __Context__: Loader<__Context__, Item>,
{
    const LIMIT: Option<u8> = <__Context__ as Loader<__Context__, Item>>::LIMIT;
    fn load(&self) {
        <__Context__ as Loader<__Context__, Item>>::load(self)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<
    __Context__,
    Item,
>: IsProviderFor<LoaderComponent, __Context__, (Item)> {
    const LIMIT: Option<u8>;
    fn load(__context__: &__Context__);
}
impl<__Provider__, __Context__, Item> Loader<__Context__, Item> for __Provider__
where
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, (Item)>,
    <__Provider__ as DelegateComponent<
        LoaderComponent,
    >>::Delegate: Loader<__Context__, Item>,
{
    const LIMIT: Option<u8> = <<__Provider__ as DelegateComponent<
        LoaderComponent,
    >>::Delegate as Loader<__Context__, Item>>::LIMIT;
    fn load(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__, Item>>::load(__context__)
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__, Item> Loader<__Context__, Item> for UseContext
where
    __Context__: CanLoad<Item>,
{
    const LIMIT: Option<u8> = <__Context__ as CanLoad<Item>>::LIMIT;
    fn load(__context__: &__Context__) {
        <__Context__ as CanLoad<Item>>::load(__context__)
    }
}
impl<__Context__, Item> IsProviderFor<LoaderComponent, __Context__, (Item)>
for UseContext
where
    __Context__: CanLoad<Item>,
{}
impl<__Context__, Item, __Components__, __Path__> Loader<__Context__, Item>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: Loader<__Context__, Item>,
{
    const LIMIT: Option<u8> = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate as Loader<__Context__, Item>>::LIMIT;
    fn load(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Item)>>::Output,
        >>::Delegate as Loader<__Context__, Item>>::load(__context__)
    }
}
impl<
    __Context__,
    Item,
    __Components__,
    __Path__,
> IsProviderFor<LoaderComponent, __Context__, (Item)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: IsProviderFor<LoaderComponent, __Context__, (Item)>
        + Loader<__Context__, Item>,
{}
impl<__Context__> Loader<__Context__, __Context__::Error> for LoadError {
    const LIMIT: Option<u8> = None;
    fn load(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, (__Context__::Error)>
for LoadError {}
///Provider `LoadError` for [`Loader`].
pub struct LoadError;
impl<__Context__, Item, Target: From<__Context__::Error>> Loader<__Context__, Item>
for LoadInto<Target> {
    const LIMIT: Option<u8> = None;
    fn load(__context__: &__Context__) {}
}
impl<
    __Context__,
    Item,
    Target: From<__Context__::Error>,
> IsProviderFor<LoaderComponent, __Context__, (Item)> for LoadInto<Target> {}
///Provider `LoadInto` for [`Loader`].
pub struct LoadInto<Target>(pub ::core::marker::PhantomData<Target>);
impl<__Context__> Loader<__Context__, u16> for LoadSized {
    const LIMIT: Option<u8> = Some(size_of::<__Context__::Error>() as u8);
    fn load(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, (u16)> for LoadSized {}
///Provider `LoadSized` for [`Loader`].
pub struct LoadSized;
///The trait for the `describe` operation.
pub trait Describe {
    ///The `describe` operation.
    fn describe(&self) -> bool;
}
impl<__Context__> Describe for __Context__
where
    Self::Error: Clone,
{
    fn describe(&self) -> bool {
        true
    }
}
///The trait for the `raise_again` operation.
pub trait RaiseAgain {
    ///The `raise_again` operation.
    fn raise_again(&self) -> bool;
}
impl<__Context__> RaiseAgain for __Context__
where
    Self: CanRaiseError<Self::Error>,
{
    fn raise_again(&self) -> bool {
        true
    }
}
pub trait CanMake
where
    Self::Error: Clone,
{
    type Output: From<Self::Error>;
    fn make(&self);
}
impl<__Context__> CanMake for __Context__
where
    Self::Error: Clone,
    __Context__: Maker<__Context__>,
{
    type Output = <__Context__ as Maker<__Context__>>::Output;
    fn make(&self) {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()>
where
    __Context__::Error: Clone,
{
    type Output: From<__Context__::Error>;
    fn make(__context__: &__Context__);
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Context__::Error: Clone,
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__::Error: Clone,
    __Context__: CanMake,
{
    type Output = <__Context__ as CanMake>::Output;
    fn make(__context__: &__Context__) {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__::Error: Clone,
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__::Error: Clone,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__::Error: Clone,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
fn main() {}
