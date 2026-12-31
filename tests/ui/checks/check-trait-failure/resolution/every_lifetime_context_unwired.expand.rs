#![feature(prelude_import)]
//! A provider that requires another context over every lifetime, where that context has no wiring.
//!
//! `ViewAll` requires `for<'a> View<'a>: CanGreet`, and `View` wires no `GreeterComponent`. The
//! tool names the entry that is missing, as it does for a context without such a lifetime.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
impl<__Context__> Viewer<__Context__> for ViewAll
where
    for<'a> View<'a>: CanGreet,
{
    fn view(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<ViewerComponent, __Context__, ()> for ViewAll
where
    for<'a> View<'a>: CanGreet,
{}
///Provider `ViewAll` for [`Viewer`].
pub struct ViewAll;
pub struct View<'a>(pub &'a str);
pub struct App;
impl DelegateComponent<ViewerComponent> for App {
    type Delegate = ViewAll;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ViewerComponent, __Context__, __Params__> for App
where
    ViewAll: IsProviderFor<ViewerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ViewerComponent, ()> for App {}
fn main() {}
