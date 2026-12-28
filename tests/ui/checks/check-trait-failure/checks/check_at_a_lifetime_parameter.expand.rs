#![feature(prelude_import)]
//! A check entry that names no parameters, for a component whose one parameter is a lifetime.
//!
//! `ReadStatic` serves `'static` alone, so the check at the unit parameters fails. The tool reports
//! `[CGP-E060]` and offers `Life<'static>`, the type by which an entry names a lifetime. A provider
//! for every lifetime would leave nothing to offer.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRead<'a> {
    fn read(&self, text: &'a str) -> &'a str;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, text: &'a str) -> &'a str {
        <__Context__ as Reader<'a, __Context__>>::read(self, text)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
>: IsProviderFor<ReaderComponent, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, text: &'a str) -> &'a str;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent>
        + IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent,
    >>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, text: &'a str) -> &'a str {
        <<__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, text)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent;
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, text: &'a str) -> &'a str {
        <__Context__ as CanRead<'a>>::read(__context__, text)
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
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
    fn read(__context__: &__Context__, text: &'a str) -> &'a str {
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
> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{}
impl<__Context__> Reader<'static, __Context__> for ReadStatic {
    fn read(__context__: &__Context__, text: &'static str) -> &'static str {
        text
    }
}
impl<__Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'static>)>
for ReadStatic {}
///Provider `ReadStatic` for [`Reader`].
pub struct ReadStatic;
pub struct App;
impl DelegateComponent<ReaderComponent> for App {
    type Delegate = ReadStatic;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReaderComponent, __Context__, __Params__> for App
where
    ReadStatic: IsProviderFor<ReaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReaderComponent, ()> for App {}
fn main() {}
