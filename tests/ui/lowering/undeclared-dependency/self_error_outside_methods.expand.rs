#![feature(prelude_import)]
//! `Self::Error` without its import in a provider's associated type and in its `where` clause.
//!
//! The tool looks for the use inside a method alone, so it leaves rustc's `E0220`, which names the
//! generated `__Context__`, although `#[use_type(HasErrorType.Error)]` is the fix here too.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanMake {
    type Output;
    fn make(&self) -> Option<Self::Output>;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: Maker<__Context__>,
{
    type Output = <__Context__ as Maker<__Context__>>::Output;
    fn make(&self) -> Option<Self::Output> {
        __Context__::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()> {
    type Output;
    fn make(__context__: &__Context__) -> Option<Self::Output>;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <__Provider__ as DelegateComponent<MakerComponent>>::Delegate::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__: CanMake,
{
    type Output = <__Context__ as CanMake>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        __Context__::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <__Components__ as DelegateComponent<__Path__>>::Delegate::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
impl<__Context__> Maker<__Context__> for MakeError {
    type Output = __Context__::Error;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        None
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeError {}
///Provider `MakeError` for [`Maker`].
pub struct MakeError;
impl<__Context__> Maker<__Context__> for MakeWhere
where
    __Context__::Error: Clone,
{
    type Output = u8;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        None
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeWhere
where
    __Context__::Error: Clone,
{}
///Provider `MakeWhere` for [`Maker`].
pub struct MakeWhere;
fn main() {}
