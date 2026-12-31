#![feature(prelude_import)]
//! Providers that call a method of the trait that they implement, on the context.
//!
//! `self.start()` asks the context for its provider of the component. With `#[uses(CanRun)]`, a
//! context that wires `RunAll` would lead back to `RunAll` itself, and its check fails for a cycle.
//! So the `[CGP-E030]` has no `help` where the call is for the types of the header: without a
//! parameter, with the same type, and by a path. The provider can call itself in place of the
//! context, as `<RunAll as Runner<Self>>::start(self)`.
//!
//! The help stays for a call with another type, which another provider can serve, and where the
//! tool cannot read the type of an argument.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRun {
    fn start(&self);
    fn run(&self);
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn start(&self) {
        <__Context__ as Runner<__Context__>>::start(self)
    }
    fn run(&self) {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn start(__context__: &__Context__);
    fn run(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn start(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::start(__context__)
    }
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
    __Context__: CanRun,
{
    fn start(__context__: &__Context__) {
        <__Context__ as CanRun>::start(__context__)
    }
    fn run(__context__: &__Context__) {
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
    fn start(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::start(__context__)
    }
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
pub trait CanShow<T: ?Sized> {
    fn show_line(&self, value: &T);
    fn show(&self, value: &T);
}
impl<__Context__, T: ?Sized> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show_line(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show_line(self, value)
    }
    fn show(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    T: ?Sized,
>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show_line(__context__: &__Context__, value: &T);
    fn show(__context__: &__Context__, value: &T);
}
impl<__Provider__, __Context__, T: ?Sized> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show_line(__context__: &__Context__, value: &T) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show_line(__context__, value)
    }
    fn show(__context__: &__Context__, value: &T) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T: ?Sized> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show_line(__context__: &__Context__, value: &T) {
        <__Context__ as CanShow<T>>::show_line(__context__, value)
    }
    fn show(__context__: &__Context__, value: &T) {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T: ?Sized> IsProviderFor<ShowerComponent, __Context__, (T)>
for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T: ?Sized, __Components__, __Path__> Shower<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show_line(__context__: &__Context__, value: &T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show_line(__context__, value)
    }
    fn show(__context__: &__Context__, value: &T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T: ?Sized,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
impl<__Context__> Runner<__Context__> for RunAll {
    fn start(__context__: &__Context__) {}
    fn run(__context__: &__Context__) {
        __context__.start();
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunAll {}
///Provider `RunAll` for [`Runner`].
pub struct RunAll;
impl<__Context__> Runner<__Context__> for RunByPath {
    fn start(__context__: &__Context__) {}
    fn run(__context__: &__Context__) {
        __Context__::start(__context__);
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunByPath {}
///Provider `RunByPath` for [`Runner`].
pub struct RunByPath;
impl<__Context__> Shower<__Context__, u8> for ShowByte {
    fn show_line(__context__: &__Context__, _value: &u8) {}
    fn show(__context__: &__Context__, value: &u8) {
        __context__.show_line(value);
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowByte {}
///Provider `ShowByte` for [`Shower`].
pub struct ShowByte;
impl<__Context__, T> Shower<__Context__, Vec<T>> for ShowList {
    fn show_line(__context__: &__Context__, _value: &Vec<T>) {}
    fn show(__context__: &__Context__, value: &Vec<T>) {
        __context__.show_line(value);
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (Vec<T>)> for ShowList {}
///Provider `ShowList` for [`Shower`].
pub struct ShowList;
impl<__Context__> Shower<__Context__, String> for ShowText {
    fn show_line(__context__: &__Context__, value: &String) {
        __context__.show(value.as_str());
    }
    fn show(__context__: &__Context__, _value: &String) {}
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (String)> for ShowText {}
///Provider `ShowText` for [`Shower`].
pub struct ShowText;
impl<__Context__, T> Shower<__Context__, Option<T>> for ShowEach {
    fn show_line(__context__: &__Context__, _value: &Option<T>) {}
    fn show(__context__: &__Context__, value: &Option<T>) {
        value.iter().for_each(|item| __context__.show_line(item));
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (Option<T>)>
for ShowEach {}
///Provider `ShowEach` for [`Shower`].
pub struct ShowEach;
fn main() {}
