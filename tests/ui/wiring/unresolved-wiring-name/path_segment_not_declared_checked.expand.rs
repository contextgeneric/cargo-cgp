#![feature(prelude_import)]
//! A check of a component whose provider shows two types, beside a path with a type that nothing
//! declares.
//!
//! The output must show the error on `Missing` alone. The table has no entry for `u16`, so the
//! path on `Missing` can stand for it. Every provider is right, and a `[CGP-E020]` on the check
//! would be false.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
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
    fn show(__context__: &__Context__, value: &T) {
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
    fn show(__context__: &__Context__, value: &T) {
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
impl<__Context__, T> Shower<__Context__, T> for ShowAny {
    fn show(__context__: &__Context__, _value: &T) {}
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowAny {}
///Provider `ShowAny` for [`Shower`].
pub struct ShowAny;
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
impl<__Context__> Starter<__Context__> for StartByShow
where
    __Context__: CanShow<u8> + CanShow<u16>,
{
    fn start(__context__: &__Context__) {
        __context__.show(&1u8);
        __context__.show(&1u16);
    }
}
impl<__Context__> IsProviderFor<StarterComponent, __Context__, ()> for StartByShow
where
    __Context__: CanShow<u8> + CanShow<u16>,
{}
///Provider `StartByShow` for [`Starter`].
pub struct StartByShow;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<StarterComponent> for App {
    type Delegate = StartByShow;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StarterComponent, __Context__, __Params__> for App
where
    StartByShow: IsProviderFor<StarterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Missing, __Wildcard__>>> for App {
    type Delegate = ShowAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Missing, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowAny: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Missing, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>> for App {
    type Delegate = ShowAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowAny: IsProviderFor<
        PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<StarterComponent, ()> for App {}
fn main() {}
