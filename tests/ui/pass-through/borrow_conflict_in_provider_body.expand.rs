#![feature(prelude_import)]
//! The body of a `#[cgp_impl]` borrows `self` in the head of a `match` and again, mutably, in an
//! arm, while a temporary keeps the first borrow. Both labels of the `E0502` must be on the `self`
//! of their line, and not on the attribute, which replaces each `self` by the context.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanLook {
    fn look(&self) -> Option<u32>;
}
pub trait HasView<'a> {
    type View: CanLook;
    fn view(&'a self) -> Self::View;
}
pub trait CanRecord {
    fn record(&mut self, value: u32) -> u32;
}
pub trait CanRun {
    fn run(&mut self) -> Option<u32>;
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn run(&mut self) -> Option<u32> {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn run(__context__: &mut __Context__) -> Option<u32>;
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &mut __Context__) -> Option<u32> {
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
    fn run(__context__: &mut __Context__) -> Option<u32> {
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
    fn run(__context__: &mut __Context__) -> Option<u32> {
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
impl<__Context__> Runner<__Context__> for RunByView
where
    __Context__: for<'a> HasView<'a>,
    __Context__: CanRecord,
{
    fn run(__context__: &mut __Context__) -> Option<u32> {
        match __context__.view().look()? {
            0 => None,
            value => Some(__context__.record(value)),
        }
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunByView
where
    __Context__: for<'a> HasView<'a>,
    __Context__: CanRecord,
{}
///Provider `RunByView` for [`Runner`].
pub struct RunByView;
fn main() {}
