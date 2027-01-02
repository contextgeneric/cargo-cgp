#![feature(prelude_import)]
//! Providers of a component that requires the abstract type `Error`, beside names that only look
//! like a bare use of it.
//!
//! The import that the component's requirement asks for rewrites a bare `Error` alone. It leaves
//! `Error<u8>` and the `Error` of a function inside the provider, and it does not reach the other
//! of two nested providers. So the `[CGP-E035]` stands at the bare use, `LoadBesideHelper` and
//! `LoadAround` get a `[CGP-E036]` each, and rustc's error on each other name stays.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanLoad: HasErrorType {
    fn load(&self) -> Result<u8, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: HasErrorType,
    __Context__: Loader<__Context__>,
{
    fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
        <__Context__ as Loader<__Context__>>::load(self)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error>;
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
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__)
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
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoad>::load(__context__)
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
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__)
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
impl<__Context__> Loader<__Context__> for LoadWithArgument {
    fn load(__context__: &__Context__) -> Result<u8, Error> {
        let _late: Option<Error<u8>> = None;
        Ok(0)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadWithArgument {}
///Provider `LoadWithArgument` for [`Loader`].
pub struct LoadWithArgument;
impl<__Context__> Loader<__Context__> for LoadWithEarlyArgument {
    fn load(__context__: &__Context__) -> Result<Vec<Error<u8>>, Error> {
        Ok(Vec::new())
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()>
for LoadWithEarlyArgument {}
///Provider `LoadWithEarlyArgument` for [`Loader`].
pub struct LoadWithEarlyArgument;
impl<__Context__> Loader<__Context__> for LoadBesideHelper {
    fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        fn helper() -> Option<Error> {
            None
        }
        Ok(0)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadBesideHelper {}
///Provider `LoadBesideHelper` for [`Loader`].
pub struct LoadBesideHelper;
impl<__Context__> Loader<__Context__> for LoadAround {
    fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        impl<__Context__> Loader<__Context__> for LoadInside {
            fn load(__context__: &__Context__) -> Result<u8, Error> {
                Ok(0)
            }
        }
        impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()>
        for LoadInside {}
        ///Provider `LoadInside` for [`Loader`].
        pub struct LoadInside;
        Ok(0)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadAround {}
///Provider `LoadAround` for [`Loader`].
pub struct LoadAround;
fn main() {}
