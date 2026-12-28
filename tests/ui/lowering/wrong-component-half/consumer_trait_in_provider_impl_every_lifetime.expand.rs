#![feature(prelude_import)]
//! A `#[cgp_impl]` header that names the consumer trait, on a provider that is required for a
//! context over every lifetime.
//!
//! `ViewWith` requires `Inner: for<'a> Greeter<View<'a>>`. The impl of `GreetUnit` names
//! `CanGreet`, and needs a `Unit` of `u8` where it is `u16`. The tool reports the header as
//! `[CGP-E032]`, and the type of `Unit` as the cause of the failing check, which outlives the
//! correction of the header.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasUnit {
    type Unit;
}
impl<T> HasUnit for T {
    type Unit = u16;
}
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> CanGreet<__Context__> for GreetUnit
where
    __Context__: HasUnit<Unit = u8>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetUnit
where
    __Context__: HasUnit<Unit = u8>,
{}
///Provider `GreetUnit` for [`CanGreet`].
pub struct GreetUnit;
pub trait CanView {
    fn view(&self);
}
impl<__Context__> CanView for __Context__
where
    __Context__: Viewer<__Context__>,
{
    fn view(&self) {
        <__Context__ as Viewer<__Context__>>::view(self)
    }
}
///Provider trait for [`CanView`]. A provider imports this trait's component key, [`ViewerComponent`], beside it.
pub trait Viewer<__Context__>: IsProviderFor<ViewerComponent, __Context__, ()> {
    fn view(__context__: &__Context__);
}
impl<__Provider__, __Context__> Viewer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ViewerComponent>
        + IsProviderFor<ViewerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ViewerComponent>>::Delegate: Viewer<__Context__>,
{
    fn view(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ViewerComponent,
        >>::Delegate as Viewer<__Context__>>::view(__context__)
    }
}
///Component marker for [`CanView`].
pub struct ViewerComponent;
impl<__Context__> Viewer<__Context__> for UseContext
where
    __Context__: CanView,
{
    fn view(__context__: &__Context__) {
        <__Context__ as CanView>::view(__context__)
    }
}
impl<__Context__> IsProviderFor<ViewerComponent, __Context__, ()> for UseContext
where
    __Context__: CanView,
{}
impl<__Context__, __Components__, __Path__> Viewer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Viewer<__Context__>,
{
    fn view(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Viewer<__Context__>>::view(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ViewerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ViewerComponent, __Context__, ()> + Viewer<__Context__>,
{}
impl<__Context__, Inner> Viewer<__Context__> for ViewWith<Inner>
where
    Inner: for<'a> Greeter<View<'a>>,
{
    fn view(__context__: &__Context__) {}
}
impl<__Context__, Inner> IsProviderFor<ViewerComponent, __Context__, ()>
for ViewWith<Inner>
where
    Inner: for<'a> Greeter<View<'a>>,
{}
///Provider `ViewWith` for [`Viewer`].
pub struct ViewWith<Inner>(pub ::core::marker::PhantomData<Inner>);
pub struct View<'a>(pub &'a str);
pub struct App;
impl DelegateComponent<ViewerComponent> for App {
    type Delegate = ViewWith<GreetUnit>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ViewerComponent, __Context__, __Params__> for App
where
    ViewWith<GreetUnit>: IsProviderFor<ViewerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ViewerComponent, ()> for App {}
fn main() {}
