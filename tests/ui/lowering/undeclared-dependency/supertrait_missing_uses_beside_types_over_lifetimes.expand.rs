#![feature(prelude_import)]
//! A requirement over every lifetime for a trait with a type, `for<'b> HasView<'b>`, in providers
//! that name the type for one lifetime and for each.
//!
//! The one declaration makes both types well-formed. rustc's errors on them stay beside the
//! `[CGP-E036]`, since the tool reads no type from a bound over every lifetime.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasView<'a> {
    type View;
}
pub trait CanView: for<'b> HasView<'b> {
    fn view(&self);
}
impl<__Context__> CanView for __Context__
where
    __Context__: for<'b> HasView<'b>,
    __Context__: Viewer<__Context__>,
{
    fn view(&self) {
        <__Context__ as Viewer<__Context__>>::view(self)
    }
}
///Provider trait for [`CanView`]. A provider imports this trait's component key, [`ViewerComponent`], beside it.
pub trait Viewer<__Context__>: IsProviderFor<ViewerComponent, __Context__, ()>
where
    __Context__: for<'b> HasView<'b>,
{
    fn view(__context__: &__Context__);
}
impl<__Provider__, __Context__> Viewer<__Context__> for __Provider__
where
    __Context__: for<'b> HasView<'b>,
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
    __Context__: for<'b> HasView<'b>,
    __Context__: CanView,
{
    fn view(__context__: &__Context__) {
        <__Context__ as CanView>::view(__context__)
    }
}
impl<__Context__> IsProviderFor<ViewerComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> HasView<'b>,
    __Context__: CanView,
{}
impl<__Context__, __Components__, __Path__> Viewer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> HasView<'b>,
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
    __Context__: for<'b> HasView<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ViewerComponent, __Context__, ()> + Viewer<__Context__>,
{}
impl<__Context__> Viewer<__Context__> for ViewOnce {
    fn view(__context__: &__Context__) {
        let _view: Option<<__Context__ as HasView<'static>>::View> = None;
    }
}
impl<__Context__> IsProviderFor<ViewerComponent, __Context__, ()> for ViewOnce {}
///Provider `ViewOnce` for [`Viewer`].
pub struct ViewOnce;
impl<__Context__> Viewer<__Context__> for ViewAlways {
    fn view(__context__: &__Context__) {
        let _view: Option<for<'c> fn(<__Context__ as HasView<'c>>::View)> = None;
    }
}
impl<__Context__> IsProviderFor<ViewerComponent, __Context__, ()> for ViewAlways {}
///Provider `ViewAlways` for [`Viewer`].
pub struct ViewAlways;
fn main() {}
