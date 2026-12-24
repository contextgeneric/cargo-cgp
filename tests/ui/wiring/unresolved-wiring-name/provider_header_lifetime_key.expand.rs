#![feature(prelude_import)]
//! Provider headers for a component whose key takes a lifetime, alone and beside a type.
//!
//! The macro derives each key without its parameters. For `ScannerComponent<'a, Source>`, rustc
//! reports the missing type as an `E0107`, which is `[CGP-E070]`, and the missing lifetime as an
//! `E0726` at the same name, which stays. `ReaderComponent<'a>` gives the `E0726` alone. The tool
//! does not take that code, so rustc's suggestion of `Reader<'_><'a>` stands, which is no Rust.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanScan<'a, Source> {
    fn scan(&self, source: &'a Source) -> &'a str;
}
impl<'a, __Context__, Source> CanScan<'a, Source> for __Context__
where
    __Context__: Scanner<'a, __Context__, Source>,
{
    fn scan(&self, source: &'a Source) -> &'a str {
        __Context__::scan(self, source)
    }
}
///Provider trait for [`CanScan`]. A provider imports this trait's component key, [`ScannerComponent`], beside it.
pub trait Scanner<
    'a,
    __Context__,
    Source,
>: IsProviderFor<ScannerComponent<'a, Source>, __Context__, (Life<'a>, Source)> {
    fn scan(__context__: &__Context__, source: &'a Source) -> &'a str;
}
impl<'a, __Provider__, __Context__, Source> Scanner<'a, __Context__, Source>
for __Provider__
where
    __Provider__: DelegateComponent<ScannerComponent<'a, Source>>
        + IsProviderFor<ScannerComponent<'a, Source>, __Context__, (Life<'a>, Source)>,
    <__Provider__ as DelegateComponent<
        ScannerComponent<'a, Source>,
    >>::Delegate: Scanner<'a, __Context__, Source>,
{
    fn scan(__context__: &__Context__, source: &'a Source) -> &'a str {
        <__Provider__ as DelegateComponent<
            ScannerComponent<'a, Source>,
        >>::Delegate::scan(__context__, source)
    }
}
///Component marker for [`CanScan`].
pub struct ScannerComponent<'a, Source>(
    pub ::core::marker::PhantomData<(Life<'a>, Source)>,
);
impl<'a, __Context__, Source> Scanner<'a, __Context__, Source> for UseContext
where
    __Context__: CanScan<'a, Source>,
{
    fn scan(__context__: &__Context__, source: &'a Source) -> &'a str {
        __Context__::scan(__context__, source)
    }
}
impl<
    'a,
    __Context__,
    Source,
> IsProviderFor<ScannerComponent<'a, Source>, __Context__, (Life<'a>, Source)>
for UseContext
where
    __Context__: CanScan<'a, Source>,
{}
impl<'a, __Context__, Source, __Components__, __Path__> Scanner<'a, __Context__, Source>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Source)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Source)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Source)>>::Output,
    >>::Delegate: Scanner<'a, __Context__, Source>,
{
    fn scan(__context__: &__Context__, source: &'a Source) -> &'a str {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Source)>>::Output,
        >>::Delegate::scan(__context__, source)
    }
}
impl<
    'a,
    __Context__,
    Source,
    __Components__,
    __Path__,
> IsProviderFor<ScannerComponent<'a, Source>, __Context__, (Life<'a>, Source)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Source)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Source)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Source)>>::Output,
    >>::Delegate: Scanner<'a, __Context__, Source>,
{}
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, source: &'a str) -> &'a str {
        __Context__::read(self, source)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
>: IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent<'a>>
        + IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent<'a>,
    >>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <__Provider__ as DelegateComponent<
            ReaderComponent<'a>,
        >>::Delegate::read(__context__, source)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent<'a>(pub ::core::marker::PhantomData<Life<'a>>);
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        __Context__::read(__context__, source)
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
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate::read(__context__, source)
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
impl<'a, __Context__> Scanner<'a, __Context__, u32> for ScanNumber {
    fn scan(__context__: &__Context__, _source: &'a u32) -> &'a str {
        ""
    }
}
impl<'a, __Context__> IsProviderFor<ScannerComponent, __Context__, (Life<'a>, u32)>
for ScanNumber {}
///Provider `ScanNumber` for [`Scanner`].
pub struct ScanNumber;
impl<'a, __Context__> Reader<'a, __Context__> for ReadText {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        source
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
for ReadText {}
///Provider `ReadText` for [`Reader`].
pub struct ReadText;
fn main() {}
