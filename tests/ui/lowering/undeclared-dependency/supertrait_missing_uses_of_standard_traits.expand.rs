#![feature(prelude_import)]
//! Providers that lack a requirement of their component for `Send`, `Iterator`, or `Display`.
//!
//! These traits give their errors a message of their own, such as "`__Context__` cannot be sent
//! between threads safely". The tool looks for the bound in the message, so it leaves them,
//! although `#[uses]` for the trait is the fix.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Display;
use cgp::prelude::*;
pub trait CanRun: Send {
    fn run(&self);
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Send,
    __Context__: Runner<__Context__>,
{
    fn run(&self) {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()>
where
    __Context__: Send,
{
    fn run(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Context__: Send,
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
///Component marker for [`CanRun`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: Send,
    __Context__: CanRun,
{
    fn run(__context__: &__Context__) {
        <__Context__ as CanRun>::run(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: Send,
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Send,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RunnerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Send,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
impl<__Context__> Runner<__Context__> for RunNothing {
    fn run(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunNothing {}
///Provider `RunNothing` for [`Runner`].
pub struct RunNothing;
pub trait CanCount: Iterator<Item = u8> {
    fn count_all(&self);
}
impl<__Context__> CanCount for __Context__
where
    __Context__: Iterator<Item = u8>,
    __Context__: Counter<__Context__>,
{
    fn count_all(&self) {
        <__Context__ as Counter<__Context__>>::count_all(self)
    }
}
///Provider trait for [`CanCount`]. A provider imports this trait's component key, [`CounterComponent`], beside it.
pub trait Counter<__Context__>: IsProviderFor<CounterComponent, __Context__, ()>
where
    __Context__: Iterator<Item = u8>,
{
    fn count_all(__context__: &__Context__);
}
impl<__Provider__, __Context__> Counter<__Context__> for __Provider__
where
    __Context__: Iterator<Item = u8>,
    __Provider__: DelegateComponent<CounterComponent>
        + IsProviderFor<CounterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CounterComponent,
    >>::Delegate: Counter<__Context__>,
{
    fn count_all(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::count_all(__context__)
    }
}
///Component marker for [`CanCount`].
pub struct CounterComponent;
impl<__Context__> Counter<__Context__> for UseContext
where
    __Context__: Iterator<Item = u8>,
    __Context__: CanCount,
{
    fn count_all(__context__: &__Context__) {
        <__Context__ as CanCount>::count_all(__context__)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for UseContext
where
    __Context__: Iterator<Item = u8>,
    __Context__: CanCount,
{}
impl<__Context__, __Components__, __Path__> Counter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Iterator<Item = u8>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Counter<__Context__>,
{
    fn count_all(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::count_all(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CounterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Iterator<Item = u8>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CounterComponent, __Context__, ()>
        + Counter<__Context__>,
{}
impl<__Context__> Counter<__Context__> for CountNothing {
    fn count_all(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for CountNothing {}
///Provider `CountNothing` for [`Counter`].
pub struct CountNothing;
pub trait CanPrint: Display {
    fn print(&self);
}
impl<__Context__> CanPrint for __Context__
where
    __Context__: Display,
    __Context__: Printer<__Context__>,
{
    fn print(&self) {
        <__Context__ as Printer<__Context__>>::print(self)
    }
}
///Provider trait for [`CanPrint`]. A provider imports this trait's component key, [`PrinterComponent`], beside it.
pub trait Printer<__Context__>: IsProviderFor<PrinterComponent, __Context__, ()>
where
    __Context__: Display,
{
    fn print(__context__: &__Context__);
}
impl<__Provider__, __Context__> Printer<__Context__> for __Provider__
where
    __Context__: Display,
    __Provider__: DelegateComponent<PrinterComponent>
        + IsProviderFor<PrinterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        PrinterComponent,
    >>::Delegate: Printer<__Context__>,
{
    fn print(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            PrinterComponent,
        >>::Delegate as Printer<__Context__>>::print(__context__)
    }
}
///Component marker for [`CanPrint`].
pub struct PrinterComponent;
impl<__Context__> Printer<__Context__> for UseContext
where
    __Context__: Display,
    __Context__: CanPrint,
{
    fn print(__context__: &__Context__) {
        <__Context__ as CanPrint>::print(__context__)
    }
}
impl<__Context__> IsProviderFor<PrinterComponent, __Context__, ()> for UseContext
where
    __Context__: Display,
    __Context__: CanPrint,
{}
impl<__Context__, __Components__, __Path__> Printer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Display,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Printer<__Context__>,
{
    fn print(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Printer<__Context__>>::print(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PrinterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Display,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PrinterComponent, __Context__, ()>
        + Printer<__Context__>,
{}
impl<__Context__> Printer<__Context__> for PrintNothing {
    fn print(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<PrinterComponent, __Context__, ()> for PrintNothing {}
///Provider `PrintNothing` for [`Printer`].
pub struct PrintNothing;
fn main() {}
