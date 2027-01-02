#![feature(prelude_import)]
//! Failures whose root-cause *sets* overlap without being equal, coalesced into one block.
//!
//! One omitted wiring entry (a single generic key covering every element type) is reached at two
//! instantiations, so it surfaces as two distinct missing-delegate root causes. Each
//! `check_components!` entry reaches one of the two, and the call of `report_both` reaches both. No
//! two of those three cause sets are equal, so a grouping by an *identical* cause set would report
//! one mistake as three blocks. The block at the call would be the worst of them: its roots are the
//! ones that the check blocks have drawn, so its own chain would be cut short against theirs, on
//! the one diagnostic at code that the programmer wrote.
//!
//! Pins the grouping by a shared cause: each of the three failures shares a cause with another, so
//! a single `[CGP-E001]` block names the affected consumers, points at all three sites (the first
//! as its caret), lists both causes, and renders the chains.
//!
//! Reproduces the [check-trait failure] class.
//!
//! [check-trait failure]:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Display;
use cgp::prelude::*;
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> String;
}
impl<__Context__, Value> CanEncode<Value> for __Context__
where
    __Context__: Encoder<__Context__, Value>,
{
    fn encode(&self, value: &Value) -> String {
        <__Context__ as Encoder<__Context__, Value>>::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<
    __Context__,
    Value,
>: IsProviderFor<EncoderComponent, __Context__, (Value)> {
    fn encode(__context__: &__Context__, value: &Value) -> String;
}
impl<__Provider__, __Context__, Value> Encoder<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> String {
        <<__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate as Encoder<__Context__, Value>>::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
impl<__Context__, Value> Encoder<__Context__, Value> for UseContext
where
    __Context__: CanEncode<Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> String {
        <__Context__ as CanEncode<Value>>::encode(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<EncoderComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanEncode<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Encoder<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Encoder<__Context__, Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Encoder<__Context__, Value>>::encode(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<EncoderComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (Value)>
        + Encoder<__Context__, Value>,
{}
/// Encodes any `Display` value directly.
impl<__Context__, Value: Display> Encoder<__Context__, Value> for EncodeDisplay {
    fn encode(__context__: &__Context__, value: &Value) -> String {
        value.to_string()
    }
}
impl<__Context__, Value: Display> IsProviderFor<EncoderComponent, __Context__, (Value)>
for EncodeDisplay {}
///Provider `EncodeDisplay` for [`Encoder`].
pub struct EncodeDisplay;
/// The wrapper a container encoder hands each of its elements to. One generic wiring entry covers
/// every element type at once, so omitting that entry leaves one missing key per element type the
/// wiring actually reaches.
pub struct Element<Value>(pub Value);
pub trait CanReportFirst {
    fn report_first(&self) -> String;
}
impl<__Context__> CanReportFirst for __Context__
where
    __Context__: FirstReporter<__Context__>,
{
    fn report_first(&self) -> String {
        <__Context__ as FirstReporter<__Context__>>::report_first(self)
    }
}
///Provider trait for [`CanReportFirst`]. A provider imports this trait's component key, [`FirstReporterComponent`], beside it.
pub trait FirstReporter<
    __Context__,
>: IsProviderFor<FirstReporterComponent, __Context__, ()> {
    fn report_first(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> FirstReporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FirstReporterComponent>
        + IsProviderFor<FirstReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FirstReporterComponent,
    >>::Delegate: FirstReporter<__Context__>,
{
    fn report_first(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            FirstReporterComponent,
        >>::Delegate as FirstReporter<__Context__>>::report_first(__context__)
    }
}
///Component marker for [`CanReportFirst`].
pub struct FirstReporterComponent;
impl<__Context__> FirstReporter<__Context__> for UseContext
where
    __Context__: CanReportFirst,
{
    fn report_first(__context__: &__Context__) -> String {
        <__Context__ as CanReportFirst>::report_first(__context__)
    }
}
impl<__Context__> IsProviderFor<FirstReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReportFirst,
{}
impl<__Context__, __Components__, __Path__> FirstReporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: FirstReporter<__Context__>,
{
    fn report_first(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as FirstReporter<__Context__>>::report_first(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FirstReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FirstReporterComponent, __Context__, ()>
        + FirstReporter<__Context__>,
{}
impl<__Context__> FirstReporter<__Context__> for ReportFirst
where
    __Context__: CanEncode<Element<u32>>,
{
    fn report_first(__context__: &__Context__) -> String {
        __context__.encode(&Element(1u32))
    }
}
impl<__Context__> IsProviderFor<FirstReporterComponent, __Context__, ()> for ReportFirst
where
    __Context__: CanEncode<Element<u32>>,
{}
///Provider `ReportFirst` for [`FirstReporter`].
pub struct ReportFirst;
pub trait CanReportSecond {
    fn report_second(&self) -> String;
}
impl<__Context__> CanReportSecond for __Context__
where
    __Context__: SecondReporter<__Context__>,
{
    fn report_second(&self) -> String {
        <__Context__ as SecondReporter<__Context__>>::report_second(self)
    }
}
///Provider trait for [`CanReportSecond`]. A provider imports this trait's component key, [`SecondReporterComponent`], beside it.
pub trait SecondReporter<
    __Context__,
>: IsProviderFor<SecondReporterComponent, __Context__, ()> {
    fn report_second(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> SecondReporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<SecondReporterComponent>
        + IsProviderFor<SecondReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        SecondReporterComponent,
    >>::Delegate: SecondReporter<__Context__>,
{
    fn report_second(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            SecondReporterComponent,
        >>::Delegate as SecondReporter<__Context__>>::report_second(__context__)
    }
}
///Component marker for [`CanReportSecond`].
pub struct SecondReporterComponent;
impl<__Context__> SecondReporter<__Context__> for UseContext
where
    __Context__: CanReportSecond,
{
    fn report_second(__context__: &__Context__) -> String {
        <__Context__ as CanReportSecond>::report_second(__context__)
    }
}
impl<__Context__> IsProviderFor<SecondReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReportSecond,
{}
impl<__Context__, __Components__, __Path__> SecondReporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: SecondReporter<__Context__>,
{
    fn report_second(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as SecondReporter<__Context__>>::report_second(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<SecondReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SecondReporterComponent, __Context__, ()>
        + SecondReporter<__Context__>,
{}
impl<__Context__> SecondReporter<__Context__> for ReportSecond
where
    __Context__: CanEncode<Element<u64>>,
{
    fn report_second(__context__: &__Context__) -> String {
        __context__.encode(&Element(2u64))
    }
}
impl<__Context__> IsProviderFor<SecondReporterComponent, __Context__, ()>
for ReportSecond
where
    __Context__: CanEncode<Element<u64>>,
{}
///Provider `ReportSecond` for [`SecondReporter`].
pub struct ReportSecond;
pub trait CanReportBoth {
    fn report_both(&self) -> String;
}
impl<__Context__> CanReportBoth for __Context__
where
    __Context__: BothReporter<__Context__>,
{
    fn report_both(&self) -> String {
        <__Context__ as BothReporter<__Context__>>::report_both(self)
    }
}
///Provider trait for [`CanReportBoth`]. A provider imports this trait's component key, [`BothReporterComponent`], beside it.
pub trait BothReporter<
    __Context__,
>: IsProviderFor<BothReporterComponent, __Context__, ()> {
    fn report_both(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> BothReporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BothReporterComponent>
        + IsProviderFor<BothReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BothReporterComponent,
    >>::Delegate: BothReporter<__Context__>,
{
    fn report_both(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            BothReporterComponent,
        >>::Delegate as BothReporter<__Context__>>::report_both(__context__)
    }
}
///Component marker for [`CanReportBoth`].
pub struct BothReporterComponent;
impl<__Context__> BothReporter<__Context__> for UseContext
where
    __Context__: CanReportBoth,
{
    fn report_both(__context__: &__Context__) -> String {
        <__Context__ as CanReportBoth>::report_both(__context__)
    }
}
impl<__Context__> IsProviderFor<BothReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReportBoth,
{}
impl<__Context__, __Components__, __Path__> BothReporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BothReporter<__Context__>,
{
    fn report_both(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BothReporter<__Context__>>::report_both(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BothReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BothReporterComponent, __Context__, ()>
        + BothReporter<__Context__>,
{}
impl<__Context__> BothReporter<__Context__> for ReportBoth
where
    __Context__: CanEncode<Element<u32>> + CanEncode<Element<u64>>,
{
    fn report_both(__context__: &__Context__) -> String {
        __context__.encode(&Element(1u32)) + &__context__.encode(&Element(2u64))
    }
}
impl<__Context__> IsProviderFor<BothReporterComponent, __Context__, ()> for ReportBoth
where
    __Context__: CanEncode<Element<u32>> + CanEncode<Element<u64>>,
{}
///Provider `ReportBoth` for [`BothReporter`].
pub struct ReportBoth;
pub struct App;
impl DelegateComponent<EncoderComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@EncoderComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<EncoderComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@EncoderComponent),
    >: IsProviderFor<EncoderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FirstReporterComponent> for App {
    type Delegate = ReportFirst;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FirstReporterComponent, __Context__, __Params__> for App
where
    ReportFirst: IsProviderFor<FirstReporterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SecondReporterComponent> for App {
    type Delegate = ReportSecond;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SecondReporterComponent, __Context__, __Params__> for App
where
    ReportSecond: IsProviderFor<SecondReporterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<BothReporterComponent> for App {
    type Delegate = ReportBoth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<BothReporterComponent, __Context__, __Params__> for App
where
    ReportBoth: IsProviderFor<BothReporterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<u32, __Wildcard__>>> for App {
    type Delegate = EncodeDisplay;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<u32, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeDisplay: IsProviderFor<
        PathCons<EncoderComponent, PathCons<u32, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<u64, __Wildcard__>>> for App {
    type Delegate = EncodeDisplay;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<u64, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeDisplay: IsProviderFor<
        PathCons<EncoderComponent, PathCons<u64, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<FirstReporterComponent, ()> for App {}
impl __CheckApp<SecondReporterComponent, ()> for App {}
pub struct Holder {
    pub app: App,
}
fn main() {
    let holder = Holder { app: App };
    let _ = holder.app.report_both();
}
