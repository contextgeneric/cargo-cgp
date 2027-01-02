#![feature(prelude_import)]
//! A check of a component whose provider requires a lookup that grows through two others.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u8>`. `ShowByPrint` provides `CanShow<T>`
//! by requiring `CanPrint<T>`, and `PrintInVec` provides `CanPrint<T>` by requiring
//! `CanShow<Vec<T>>`. The tool names the first larger requirement, `CanShow<Vec<u8>>`, and its help
//! says to replace `PrintInVec`, which requires it.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanStart {
    fn start(&self);
}
impl<__Context__> CanStart for __Context__
where
    __Context__: Starter<__Context__>,
{
    fn start(&self) {
        <__Context__ as Starter<__Context__>>::start(self)
    }
}
///Provider trait for [`CanStart`]. A provider imports this trait's component key, [`StarterComponent`], beside it.
pub trait Starter<__Context__>: IsProviderFor<StarterComponent, __Context__, ()> {
    fn start(__context__: &__Context__);
}
impl<__Provider__, __Context__> Starter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<StarterComponent>
        + IsProviderFor<StarterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        StarterComponent,
    >>::Delegate: Starter<__Context__>,
{
    fn start(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            StarterComponent,
        >>::Delegate as Starter<__Context__>>::start(__context__)
    }
}
///Component marker for [`CanStart`].
pub struct StarterComponent;
impl<__Context__> Starter<__Context__> for UseContext
where
    __Context__: CanStart,
{
    fn start(__context__: &__Context__) {
        <__Context__ as CanStart>::start(__context__)
    }
}
impl<__Context__> IsProviderFor<StarterComponent, __Context__, ()> for UseContext
where
    __Context__: CanStart,
{}
impl<__Context__, __Components__, __Path__> Starter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Starter<__Context__>,
{
    fn start(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Starter<__Context__>>::start(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<StarterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<StarterComponent, __Context__, ()>
        + Starter<__Context__>,
{}
pub trait CanShow<T> {
    fn show(&self, value: T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: T);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: T) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: T) {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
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
    fn show(__context__: &__Context__, value: T) {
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
pub trait CanPrint<T> {
    fn print(&self, value: T);
}
impl<__Context__, T> CanPrint<T> for __Context__
where
    __Context__: Printer<__Context__, T>,
{
    fn print(&self, value: T) {
        <__Context__ as Printer<__Context__, T>>::print(self, value)
    }
}
///Provider trait for [`CanPrint`]. A provider imports this trait's component key, [`PrinterComponent`], beside it.
pub trait Printer<__Context__, T>: IsProviderFor<PrinterComponent, __Context__, (T)> {
    fn print(__context__: &__Context__, value: T);
}
impl<__Provider__, __Context__, T> Printer<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<PrinterComponent>
        + IsProviderFor<PrinterComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        PrinterComponent,
    >>::Delegate: Printer<__Context__, T>,
{
    fn print(__context__: &__Context__, value: T) {
        <<__Provider__ as DelegateComponent<
            PrinterComponent,
        >>::Delegate as Printer<__Context__, T>>::print(__context__, value)
    }
}
///Component marker for [`CanPrint`].
pub struct PrinterComponent;
impl<__Context__, T> Printer<__Context__, T> for UseContext
where
    __Context__: CanPrint<T>,
{
    fn print(__context__: &__Context__, value: T) {
        <__Context__ as CanPrint<T>>::print(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<PrinterComponent, __Context__, (T)> for UseContext
where
    __Context__: CanPrint<T>,
{}
impl<__Context__, T, __Components__, __Path__> Printer<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Printer<__Context__, T>,
{
    fn print(__context__: &__Context__, value: T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Printer<__Context__, T>>::print(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<PrinterComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<PrinterComponent, __Context__, (T)>
        + Printer<__Context__, T>,
{}
impl<__Context__, T> Shower<__Context__, T> for ShowByPrint
where
    __Context__: CanPrint<T>,
{
    fn show(__context__: &__Context__, value: T) {
        __context__.print(value);
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowByPrint
where
    __Context__: CanPrint<T>,
{}
///Provider `ShowByPrint` for [`Shower`].
pub struct ShowByPrint;
impl<__Context__, T> Printer<__Context__, T> for PrintInVec
where
    __Context__: CanShow<Vec<T>>,
{
    fn print(__context__: &__Context__, value: T) {
        __context__
            .show(
                ::alloc::boxed::box_assume_init_into_vec_unsafe(
                    ::alloc::intrinsics::write_box_via_move(
                        ::alloc::boxed::Box::new_uninit(),
                        [value],
                    ),
                ),
            );
    }
}
impl<__Context__, T> IsProviderFor<PrinterComponent, __Context__, (T)> for PrintInVec
where
    __Context__: CanShow<Vec<T>>,
{}
///Provider `PrintInVec` for [`Printer`].
pub struct PrintInVec;
impl<__Context__> Starter<__Context__> for StartShow
where
    __Context__: CanShow<u8>,
{
    fn start(__context__: &__Context__) {
        __context__.show(1);
    }
}
impl<__Context__> IsProviderFor<StarterComponent, __Context__, ()> for StartShow
where
    __Context__: CanShow<u8>,
{}
///Provider `StartShow` for [`Starter`].
pub struct StartShow;
pub struct App;
impl DelegateComponent<StarterComponent> for App {
    type Delegate = StartShow;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StarterComponent, __Context__, __Params__> for App
where
    StartShow: IsProviderFor<StarterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowByPrint;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowByPrint: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<PrinterComponent> for App {
    type Delegate = PrintInVec;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PrinterComponent, __Context__, __Params__> for App
where
    PrintInVec: IsProviderFor<PrinterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<StarterComponent, ()> for App {}
fn main() {}
