#![feature(prelude_import)]
//! Two traits of one name, each of which a glob brings into a module of its own.
//!
//! `Measured` needs `metric::CanMeasure` and `imperial::CanMeasure`, and `App` implements neither.
//! A module that a glob imports from is left out only where the globs bring in one item of the
//! name, so the two bounds read apart.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod metric {
    pub trait CanMeasure {}
}
pub mod imperial {
    pub trait CanMeasure {}
}
pub mod heights {
    use crate::metric::*;
    pub fn in_meters<T: CanMeasure>(_value: &T) {}
}
pub mod lengths {
    use crate::imperial::*;
    pub fn in_feet<T: CanMeasure>(_value: &T) {}
}
pub trait CanReport {
    fn report(&self);
}
impl<__Context__> CanReport for __Context__
where
    __Context__: Reporter<__Context__>,
{
    fn report(&self) {
        <__Context__ as Reporter<__Context__>>::report(self)
    }
}
///Provider trait for [`CanReport`]. A provider imports this trait's component key, [`ReporterComponent`], beside it.
pub trait Reporter<__Context__>: IsProviderFor<ReporterComponent, __Context__, ()> {
    fn report(__context__: &__Context__);
}
impl<__Provider__, __Context__> Reporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReporterComponent>
        + IsProviderFor<ReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ReporterComponent,
    >>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ReporterComponent,
        >>::Delegate as Reporter<__Context__>>::report(__context__)
    }
}
///Component marker for [`CanReport`].
pub struct ReporterComponent;
impl<__Context__> Reporter<__Context__> for UseContext
where
    __Context__: CanReport,
{
    fn report(__context__: &__Context__) {
        <__Context__ as CanReport>::report(__context__)
    }
}
impl<__Context__> IsProviderFor<ReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReport,
{}
impl<__Context__, __Components__, __Path__> Reporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reporter<__Context__>>::report(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ReporterComponent, __Context__, ()>
        + Reporter<__Context__>,
{}
impl<__Context__> Reporter<__Context__> for Measured
where
    __Context__: metric::CanMeasure + imperial::CanMeasure,
{
    fn report(__context__: &__Context__) {
        heights::in_meters(__context__);
        lengths::in_feet(__context__);
    }
}
impl<__Context__> IsProviderFor<ReporterComponent, __Context__, ()> for Measured
where
    __Context__: metric::CanMeasure + imperial::CanMeasure,
{}
///Provider `Measured` for [`Reporter`].
pub struct Measured;
pub struct App;
impl DelegateComponent<ReporterComponent> for App {
    type Delegate = Measured;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReporterComponent, __Context__, __Params__> for App
where
    Measured: IsProviderFor<ReporterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReporterComponent, ()> for App {}
fn main() {}
