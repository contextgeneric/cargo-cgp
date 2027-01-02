#![feature(prelude_import)]
//! A provider that requires an inner provider for a context over every lifetime, where the context
//! lacks a field that borrows for that lifetime.
//!
//! The tool names the missing field `note`. It has no help that adds the field, since the tool
//! knows the type without its lifetime, as `&str`, and a struct has to name it: `note: &'a str`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasField;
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
pub struct GreetWithNote;
impl<'a> Greeter<View<'a>> for GreetWithNote
where
    View<'a>: HasField<Symbol!("note"), Value = &'a str>,
{
    fn greet(_context: &View<'a>) {}
}
impl<'a> IsProviderFor<GreeterComponent, View<'a>, ()> for GreetWithNote
where
    View<'a>: HasField<Symbol!("note"), Value = &'a str>,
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
pub struct View<'a> {
    pub text: &'a str,
}
impl<'a> HasField<Symbol!("text")> for View<'a> {
    type Value = &'a str;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("text")>,
    ) -> &Self::Value {
        &self.text
    }
}
impl<'a> HasFieldMut<Symbol!("text")> for View<'a> {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("text")>,
    ) -> &mut Self::Value {
        &mut self.text
    }
}
pub struct App;
impl DelegateComponent<ViewerComponent> for App {
    type Delegate = ViewWith<GreetWithNote>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ViewerComponent, __Context__, __Params__> for App
where
    ViewWith<GreetWithNote>: IsProviderFor<ViewerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ViewerComponent, ()> for App {}
fn main() {}
