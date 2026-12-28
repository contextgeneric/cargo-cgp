#![feature(prelude_import)]
//! Bodies that read the constant of a trait that they do not declare.
//!
//! `doubled_limit` reads `Self::LIMIT` without `#[uses(CanLimit)]`, and `CheckInner` reads the
//! constant of an inner provider without `#[use_provider]`. The tool looks for the functions of a
//! name alone, so rustc's `E0599`s stay, which name the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanLimit {
    const LIMIT: u32;
}
impl<__Context__> CanLimit for __Context__
where
    __Context__: Limiter<__Context__>,
{
    const LIMIT: u32 = <__Context__ as Limiter<__Context__>>::LIMIT;
}
///Provider trait for [`CanLimit`]. A provider imports this trait's component key, [`LimiterComponent`], beside it.
pub trait Limiter<__Context__>: IsProviderFor<LimiterComponent, __Context__, ()> {
    const LIMIT: u32;
}
impl<__Provider__, __Context__> Limiter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LimiterComponent>
        + IsProviderFor<LimiterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LimiterComponent,
    >>::Delegate: Limiter<__Context__>,
{
    const LIMIT: u32 = <<__Provider__ as DelegateComponent<
        LimiterComponent,
    >>::Delegate as Limiter<__Context__>>::LIMIT;
}
///Component marker for [`CanLimit`].
pub struct LimiterComponent;
impl<__Context__> Limiter<__Context__> for UseContext
where
    __Context__: CanLimit,
{
    const LIMIT: u32 = <__Context__ as CanLimit>::LIMIT;
}
impl<__Context__> IsProviderFor<LimiterComponent, __Context__, ()> for UseContext
where
    __Context__: CanLimit,
{}
impl<__Context__, __Components__, __Path__> Limiter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Limiter<__Context__>,
{
    const LIMIT: u32 = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Limiter<__Context__>>::LIMIT;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LimiterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LimiterComponent, __Context__, ()>
        + Limiter<__Context__>,
{}
pub trait CanCheck {
    fn check(&self, value: u32) -> bool;
}
impl<__Context__> CanCheck for __Context__
where
    __Context__: Checker<__Context__>,
{
    fn check(&self, value: u32) -> bool {
        <__Context__ as Checker<__Context__>>::check(self, value)
    }
}
///Provider trait for [`CanCheck`]. A provider imports this trait's component key, [`CheckerComponent`], beside it.
pub trait Checker<__Context__>: IsProviderFor<CheckerComponent, __Context__, ()> {
    fn check(__context__: &__Context__, value: u32) -> bool;
}
impl<__Provider__, __Context__> Checker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CheckerComponent>
        + IsProviderFor<CheckerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CheckerComponent,
    >>::Delegate: Checker<__Context__>,
{
    fn check(__context__: &__Context__, value: u32) -> bool {
        <<__Provider__ as DelegateComponent<
            CheckerComponent,
        >>::Delegate as Checker<__Context__>>::check(__context__, value)
    }
}
///Component marker for [`CanCheck`].
pub struct CheckerComponent;
impl<__Context__> Checker<__Context__> for UseContext
where
    __Context__: CanCheck,
{
    fn check(__context__: &__Context__, value: u32) -> bool {
        <__Context__ as CanCheck>::check(__context__, value)
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for UseContext
where
    __Context__: CanCheck,
{}
impl<__Context__, __Components__, __Path__> Checker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Checker<__Context__>,
{
    fn check(__context__: &__Context__, value: u32) -> bool {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Checker<__Context__>>::check(__context__, value)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CheckerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CheckerComponent, __Context__, ()>
        + Checker<__Context__>,
{}
///The trait for the `doubled_limit` operation.
pub trait DoubledLimit {
    ///The `doubled_limit` operation.
    fn doubled_limit(&self) -> u32;
}
impl<__Context__> DoubledLimit for __Context__ {
    fn doubled_limit(&self) -> u32 {
        Self::LIMIT * 2
    }
}
impl<__Context__, Inner> Checker<__Context__> for CheckInner<Inner> {
    fn check(__context__: &__Context__, value: u32) -> bool {
        value < Inner::LIMIT
    }
}
impl<__Context__, Inner> IsProviderFor<CheckerComponent, __Context__, ()>
for CheckInner<Inner> {}
///Provider `CheckInner` for [`Checker`].
pub struct CheckInner<Inner>(pub ::core::marker::PhantomData<Inner>);
fn main() {}
