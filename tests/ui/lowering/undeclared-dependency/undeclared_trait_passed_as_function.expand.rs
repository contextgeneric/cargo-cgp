#![feature(prelude_import)]
//! Bodies that pass an undeclared trait's function as a value instead of calling it.
//!
//! `LoadNumber` passes `Self::raise_error` to `map_err` without declaring `CanRaiseError`, and
//! `SumArea` passes `Inner::area` to `map` without importing its inner provider. Each error names
//! the missing declaration, as for a call. The function gets no arguments in the body, so the help
//! on `CanRaiseError` leaves its source type for the reader. The bodies compile with
//! `#[uses(CanRaiseError<ParseIntError>)]` and `#[use_provider(Inner: AreaCalculator)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanLoad: HasErrorType {
    fn load(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: HasErrorType,
    __Context__: Loader<__Context__>,
{
    fn load(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
        <__Context__ as Loader<__Context__>>::load(self, text)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error>;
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
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__, text)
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
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoad>::load(__context__, text)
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
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__, text)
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
impl<__Context__> Loader<__Context__> for LoadNumber
where
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        text.parse::<u32>().map_err(__Context__::raise_error)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadNumber
where
    __Context__: HasErrorType,
{}
///Provider `LoadNumber` for [`Loader`].
pub struct LoadNumber;
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
impl<__Context__> CanCalculateArea for __Context__
where
    __Context__: AreaCalculator<__Context__>,
{
    fn area(&self) -> f64 {
        <__Context__ as AreaCalculator<__Context__>>::area(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
>: IsProviderFor<AreaCalculatorComponent, __Context__, ()> {
    fn area(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateArea,
{
    fn area(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateArea>::area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
where
    __Context__: CanCalculateArea,
{}
impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
impl<__Context__, Inner> AreaCalculator<__Context__> for SumArea<Inner> {
    fn area(__context__: &__Context__) -> f64 {
        [__context__, __context__].into_iter().map(Inner::area).sum()
    }
}
impl<__Context__, Inner> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for SumArea<Inner> {}
///Provider `SumArea` for [`AreaCalculator`].
pub struct SumArea<Inner>(pub ::core::marker::PhantomData<Inner>);
fn main() {}
