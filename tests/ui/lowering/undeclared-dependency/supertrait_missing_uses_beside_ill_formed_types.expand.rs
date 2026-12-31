#![feature(prelude_import)]
//! Providers that write a type of their component's requirement by its whole path, without
//! declaring the requirement.
//!
//! The types stand in a method's arguments, its result, and its body, and one comes from a trait
//! behind the required one. The `[CGP-E036]` names what to declare for `LoadLast` and
//! `PickNothing`, and the `[CGP-E035]` for `LoadBoth`, which writes `Self::Error` too. rustc also
//! reports each such type as not well-formed, and each method as stricter than its trait. The
//! declaration clears these errors as well, so the tool drops them.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasItem<Kind> {
    type Item;
}
pub trait CanFail: HasErrorType {}
pub trait CanLoad: HasErrorType {
    fn load(
        &self,
        last: Option<<Self as HasErrorType>::Error>,
    ) -> Vec<<Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: HasErrorType,
    __Context__: Loader<__Context__>,
{
    fn load(
        &self,
        last: Option<<Self as HasErrorType>::Error>,
    ) -> Vec<<Self as HasErrorType>::Error> {
        <__Context__ as Loader<__Context__>>::load(self, last)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Loader<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<LoaderComponent>>::Delegate: Loader<__Context__>,
{
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__, last)
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__> Loader<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoad,
{
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoad>::load(__context__, last)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoad,
{}
impl<__Context__, __Components__, __Path__> Loader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Loader<__Context__>,
{
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__, last)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LoaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LoaderComponent, __Context__, ()> + Loader<__Context__>,
{}
pub trait CanPick: HasItem<u8> + CanFail {
    fn pick(&self) -> Result<<Self as HasItem<u8>>::Item, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanPick for __Context__
where
    __Context__: HasItem<u8> + CanFail,
    __Context__: Picker<__Context__>,
{
    fn pick(
        &self,
    ) -> Result<<Self as HasItem<u8>>::Item, <Self as HasErrorType>::Error> {
        <__Context__ as Picker<__Context__>>::pick(self)
    }
}
///Provider trait for [`CanPick`]. A provider imports this trait's component key, [`PickerComponent`], beside it.
pub trait Picker<__Context__>: IsProviderFor<PickerComponent, __Context__, ()>
where
    __Context__: HasItem<u8> + CanFail,
{
    fn pick(
        __context__: &__Context__,
    ) -> Result<
        <__Context__ as HasItem<u8>>::Item,
        <__Context__ as HasErrorType>::Error,
    >;
}
impl<__Provider__, __Context__> Picker<__Context__> for __Provider__
where
    __Context__: HasItem<u8> + CanFail,
    __Provider__: DelegateComponent<PickerComponent>
        + IsProviderFor<PickerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<PickerComponent>>::Delegate: Picker<__Context__>,
{
    fn pick(
        __context__: &__Context__,
    ) -> Result<
        <__Context__ as HasItem<u8>>::Item,
        <__Context__ as HasErrorType>::Error,
    > {
        <<__Provider__ as DelegateComponent<
            PickerComponent,
        >>::Delegate as Picker<__Context__>>::pick(__context__)
    }
}
///Component marker for [`CanPick`].
pub struct PickerComponent;
impl<__Context__> Picker<__Context__> for UseContext
where
    __Context__: HasItem<u8> + CanFail,
    __Context__: CanPick,
{
    fn pick(
        __context__: &__Context__,
    ) -> Result<
        <__Context__ as HasItem<u8>>::Item,
        <__Context__ as HasErrorType>::Error,
    > {
        <__Context__ as CanPick>::pick(__context__)
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for UseContext
where
    __Context__: HasItem<u8> + CanFail,
    __Context__: CanPick,
{}
impl<__Context__, __Components__, __Path__> Picker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasItem<u8> + CanFail,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Picker<__Context__>,
{
    fn pick(
        __context__: &__Context__,
    ) -> Result<
        <__Context__ as HasItem<u8>>::Item,
        <__Context__ as HasErrorType>::Error,
    > {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Picker<__Context__>>::pick(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PickerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasItem<u8> + CanFail,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PickerComponent, __Context__, ()> + Picker<__Context__>,
{}
impl<__Context__> Loader<__Context__> for LoadLast {
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        let all: Vec<<__Context__ as HasErrorType>::Error> = last.into_iter().collect();
        all
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadLast {}
///Provider `LoadLast` for [`Loader`].
pub struct LoadLast;
impl<__Context__> Picker<__Context__> for PickNothing {
    fn pick(
        __context__: &__Context__,
    ) -> Result<
        <__Context__ as HasItem<u8>>::Item,
        <__Context__ as HasErrorType>::Error,
    > {
        ::core::panicking::todo_default_msg()
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for PickNothing {}
///Provider `PickNothing` for [`Picker`].
pub struct PickNothing;
impl<__Context__> Loader<__Context__> for LoadBoth {
    fn load(
        __context__: &__Context__,
        last: Option<<__Context__ as HasErrorType>::Error>,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        let first: Option<__Context__::Error> = last;
        first.into_iter().collect()
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadBoth {}
///Provider `LoadBoth` for [`Loader`].
pub struct LoadBoth;
fn main() {}
