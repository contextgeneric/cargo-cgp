#![feature(prelude_import)]
//! A component whose key takes a lifetime, needed over every lifetime and not wired.
//!
//! `ReportText` needs `for<'a> CanRead<'a>`, and `App` lacks an entry for `ReaderComponent<'a>`.
//! The message names the missing key. It has no `help`, since an entry has to name the lifetime
//! that the compiler erased.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRead<'a> {
    fn read(&self, text: &'a str) -> usize;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, text: &'a str) -> usize {
        <__Context__ as Reader<'a, __Context__>>::read(self, text)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
>: IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, text: &'a str) -> usize;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent<'a>>
        + IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent<'a>,
    >>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, text: &'a str) -> usize {
        <<__Provider__ as DelegateComponent<
            ReaderComponent<'a>,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, text)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent<'a>(pub ::core::marker::PhantomData<Life<'a>>);
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, text: &'a str) -> usize {
        <__Context__ as CanRead<'a>>::read(__context__, text)
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: CanRead<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Reader<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, text: &'a str) -> usize {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, text)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{}
pub trait CanReport {
    fn report(&self) -> usize;
}
impl<__Context__> CanReport for __Context__
where
    __Context__: Reporter<__Context__>,
{
    fn report(&self) -> usize {
        <__Context__ as Reporter<__Context__>>::report(self)
    }
}
///Provider trait for [`CanReport`]. A provider imports this trait's component key, [`ReporterComponent`], beside it.
pub trait Reporter<__Context__>: IsProviderFor<ReporterComponent, __Context__, ()> {
    fn report(__context__: &__Context__) -> usize;
}
impl<__Provider__, __Context__> Reporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReporterComponent>
        + IsProviderFor<ReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ReporterComponent,
    >>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) -> usize {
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
    fn report(__context__: &__Context__) -> usize {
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
    fn report(__context__: &__Context__) -> usize {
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
impl<Context> Reporter<Context> for ReportText
where
    Context: for<'a> CanRead<'a>,
{
    fn report(__context__: &Context) -> usize {
        __context__.read("text")
    }
}
impl<Context> IsProviderFor<ReporterComponent, Context, ()> for ReportText
where
    Context: for<'a> CanRead<'a>,
{}
///Provider `ReportText` for [`Reporter`].
pub struct ReportText;
pub struct App;
impl DelegateComponent<ReporterComponent> for App {
    type Delegate = ReportText;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReporterComponent, __Context__, __Params__> for App
where
    ReportText: IsProviderFor<ReporterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReporterComponent, ()> for App {}
fn main() {}
