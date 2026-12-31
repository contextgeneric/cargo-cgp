#![feature(prelude_import)]
//! A component whose key takes the parameter of its trait, needed for two types and not wired.
//!
//! The context needs an entry for `ShowerComponent<u8>` and one for `ShowerComponent<u16>`. The
//! message and its `help` name both keys with their argument.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: T) -> String {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent<T>, __Context__, (T)> {
    fn show(__context__: &__Context__, value: T) -> String;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent<T>>
        + IsProviderFor<ShowerComponent<T>, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent<T>,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent<T>,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent<T>(pub ::core::marker::PhantomData<T>);
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: T) -> String {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent<T>, __Context__, (T)> for UseContext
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
    fn show(__context__: &__Context__, value: T) -> String {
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
> IsProviderFor<ShowerComponent<T>, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent<T>, __Context__, (T)>
        + Shower<__Context__, T>,
{}
pub trait CanReport {
    fn report(&self) -> String;
}
impl<__Context__> CanReport for __Context__
where
    __Context__: Reporter<__Context__>,
{
    fn report(&self) -> String {
        <__Context__ as Reporter<__Context__>>::report(self)
    }
}
///Provider trait for [`CanReport`]. A provider imports this trait's component key, [`ReporterComponent`], beside it.
pub trait Reporter<__Context__>: IsProviderFor<ReporterComponent, __Context__, ()> {
    fn report(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Reporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReporterComponent>
        + IsProviderFor<ReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ReporterComponent,
    >>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) -> String {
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
    fn report(__context__: &__Context__) -> String {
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
    fn report(__context__: &__Context__) -> String {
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
impl<__Context__> Reporter<__Context__> for ReportNumbers
where
    __Context__: CanShow<u8> + CanShow<u16>,
{
    fn report(__context__: &__Context__) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(
                format_args!("{0} {1}", __context__.show(1u8), __context__.show(2u16)),
            )
        })
    }
}
impl<__Context__> IsProviderFor<ReporterComponent, __Context__, ()> for ReportNumbers
where
    __Context__: CanShow<u8> + CanShow<u16>,
{}
///Provider `ReportNumbers` for [`Reporter`].
pub struct ReportNumbers;
pub struct App;
impl DelegateComponent<ReporterComponent> for App {
    type Delegate = ReportNumbers;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReporterComponent, __Context__, __Params__> for App
where
    ReportNumbers: IsProviderFor<ReporterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReporterComponent, ()> for App {}
fn main() {}
