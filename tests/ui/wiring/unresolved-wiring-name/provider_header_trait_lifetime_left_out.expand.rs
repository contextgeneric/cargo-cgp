#![feature(prelude_import)]
//! Provider headers that leave out a lifetime of the provider trait itself.
//!
//! `impl Reader` lacks the trait's `'a`, while `ReaderComponent` takes no parameter. The `E0726` is
//! then about the trait, so it is no `[CGP-E070]`. rustc puts it on the attribute, and suggests to
//! edit the attribute into `#'_, [cgp_impl(…)]`. That is no Rust, so the tool drops the suggestion.
//! `impl Scanner` lacks the lifetime of the key `ScannerComponent<'a>` too, and that second
//! `E0726`, on the trait's name, is a `[CGP-E070]`. Its `help` keeps the key's own name for the
//! lifetime, since the header writes none.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> usize;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, source: &'a str) -> usize {
        <__Context__ as Reader<'a, __Context__>>::read(self, source)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
>: IsProviderFor<ReaderComponent, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, source: &'a str) -> usize;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent>
        + IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent,
    >>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> usize {
        <<__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent;
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, source: &'a str) -> usize {
        <__Context__ as CanRead<'a>>::read(__context__, source)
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
    fn read(__context__: &__Context__, source: &'a str) -> usize {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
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
pub trait CanScan<'a> {
    fn scan(&self, source: &'a str) -> usize;
}
impl<'a, __Context__> CanScan<'a> for __Context__
where
    __Context__: Scanner<'a, __Context__>,
{
    fn scan(&self, source: &'a str) -> usize {
        <__Context__ as Scanner<'a, __Context__>>::scan(self, source)
    }
}
///Provider trait for [`CanScan`]. A provider imports this trait's component key, [`ScannerComponent`], beside it.
pub trait Scanner<
    'a,
    __Context__,
>: IsProviderFor<ScannerComponent<'a>, __Context__, (Life<'a>)> {
    fn scan(__context__: &__Context__, source: &'a str) -> usize;
}
impl<'a, __Provider__, __Context__> Scanner<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ScannerComponent<'a>>
        + IsProviderFor<ScannerComponent<'a>, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ScannerComponent<'a>,
    >>::Delegate: Scanner<'a, __Context__>,
{
    fn scan(__context__: &__Context__, source: &'a str) -> usize {
        <<__Provider__ as DelegateComponent<
            ScannerComponent<'a>,
        >>::Delegate as Scanner<'a, __Context__>>::scan(__context__, source)
    }
}
///Component marker for [`CanScan`].
pub struct ScannerComponent<'a>(pub ::core::marker::PhantomData<Life<'a>>);
impl<'a, __Context__> Scanner<'a, __Context__> for UseContext
where
    __Context__: CanScan<'a>,
{
    fn scan(__context__: &__Context__, source: &'a str) -> usize {
        <__Context__ as CanScan<'a>>::scan(__context__, source)
    }
}
impl<'a, __Context__> IsProviderFor<ScannerComponent<'a>, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: CanScan<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Scanner<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Scanner<'a, __Context__>,
{
    fn scan(__context__: &__Context__, source: &'a str) -> usize {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Scanner<'a, __Context__>>::scan(__context__, source)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ScannerComponent<'a>, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Scanner<'a, __Context__>,
{}
impl<__Context__> Reader<__Context__> for ReadLength {
    fn read(__context__: &__Context__, source: &str) -> usize {
        source.len()
    }
}
impl<__Context__> IsProviderFor<ReaderComponent, __Context__, ()> for ReadLength {}
///Provider `ReadLength` for [`Reader`].
pub struct ReadLength;
impl<__Context__> Scanner<__Context__> for ScanLength {
    fn scan(__context__: &__Context__, source: &str) -> usize {
        source.len()
    }
}
impl<__Context__> IsProviderFor<ScannerComponent, __Context__, ()> for ScanLength {}
///Provider `ScanLength` for [`Scanner`].
pub struct ScanLength;
fn main() {}
