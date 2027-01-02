#![feature(prelude_import)]
//! A method of a `#[cgp_impl]` takes `&self` and calls a method that needs `&mut self`. The `E0596`
//! must be on the `self` of the call, and its `help` must write `&mut self` into the receiver,
//! which the macro replaces by a parameter of its own.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRecord {
    fn record(&mut self) -> u8;
}
pub trait CanRun {
    fn run(&self) -> u8;
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn run(&self) -> u8 {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn run(__context__: &__Context__) -> u8;
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) -> u8 {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
///Component marker for [`CanRun`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: CanRun,
{
    fn run(__context__: &__Context__) -> u8 {
        <__Context__ as CanRun>::run(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) -> u8 {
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
impl<__Context__> Runner<__Context__> for RunByRecord
where
    __Context__: CanRecord,
{
    fn run(__context__: &__Context__) -> u8 {
        __context__.record()
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunByRecord
where
    __Context__: CanRecord,
{}
///Provider `RunByRecord` for [`Runner`].
pub struct RunByRecord;
fn main() {}
