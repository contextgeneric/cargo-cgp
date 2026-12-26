#![feature(prelude_import)]
//! An impl on a wrapper that bounds an associated type of its context over every lifetime.
//!
//! `Wrapper<C>` is `Served` where `for<'a> <C as CanView<'a>>::Out: Send` holds. The provider of
//! `App` reads a field `name` that `App` lacks. The tool panics on the lifetime, so rustc's error
//! stays, with a note that asks to report a bug. For a bound without such a lifetime, it names the
//! missing field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanView<'a> {
    type Out;
    fn view(&self) -> Self::Out;
}
impl<'a, __Context__> CanView<'a> for __Context__
where
    __Context__: Viewer<'a, __Context__>,
{
    type Out = <__Context__ as Viewer<'a, __Context__>>::Out;
    fn view(&self) -> Self::Out {
        __Context__::view(self)
    }
}
///Provider trait for [`CanView`]. A provider imports this trait's component key, [`ViewerComponent`], beside it.
pub trait Viewer<
    'a,
    __Context__,
>: IsProviderFor<ViewerComponent, __Context__, (Life<'a>)> {
    type Out;
    fn view(__context__: &__Context__) -> Self::Out;
}
impl<'a, __Provider__, __Context__> Viewer<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ViewerComponent>
        + IsProviderFor<ViewerComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ViewerComponent,
    >>::Delegate: Viewer<'a, __Context__>,
{
    type Out = <<__Provider__ as DelegateComponent<
        ViewerComponent,
    >>::Delegate as Viewer<'a, __Context__>>::Out;
    fn view(__context__: &__Context__) -> Self::Out {
        <__Provider__ as DelegateComponent<ViewerComponent>>::Delegate::view(__context__)
    }
}
///Component marker for [`CanView`].
pub struct ViewerComponent;
impl<'a, __Context__> Viewer<'a, __Context__> for UseContext
where
    __Context__: CanView<'a>,
{
    type Out = <__Context__ as CanView<'a>>::Out;
    fn view(__context__: &__Context__) -> Self::Out {
        __Context__::view(__context__)
    }
}
impl<'a, __Context__> IsProviderFor<ViewerComponent, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: CanView<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Viewer<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Viewer<'a, __Context__>,
{
    type Out = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Viewer<'a, __Context__>>::Out;
    fn view(__context__: &__Context__) -> Self::Out {
        <__Components__ as DelegateComponent<__Path__>>::Delegate::view(__context__)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ViewerComponent, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Viewer<'a, __Context__>,
{}
impl<'a, __Context__> Viewer<'a, __Context__> for ViewName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    type Out = u8;
    fn view(__context__: &__Context__) -> u8 {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.len() as u8
    }
}
impl<'a, __Context__> IsProviderFor<ViewerComponent, __Context__, (Life<'a>)>
for ViewName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{}
///Provider `ViewName` for [`Viewer`].
pub struct ViewName;
pub struct App {
    pub other: u8,
}
impl HasField<Symbol!("other")> for App {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("other")>,
    ) -> &Self::Value {
        &self.other
    }
}
impl HasFieldMut<Symbol!("other")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("other")>,
    ) -> &mut Self::Value {
        &mut self.other
    }
}
impl DelegateComponent<ViewerComponent> for App {
    type Delegate = ViewName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ViewerComponent, __Context__, __Params__> for App
where
    ViewName: IsProviderFor<ViewerComponent, __Context__, __Params__>,
{}
pub struct Wrapper<C>(pub C);
pub trait Served {}
impl<C> Served for Wrapper<C>
where
    C: for<'a> CanView<'a>,
    for<'a> <C as CanView<'a>>::Out: Send,
{}
pub trait Serves: Served {}
impl Serves for Wrapper<App> {}
fn main() {}
