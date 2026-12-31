#![feature(prelude_import)]
//! A dyn type of a `#[derive_dyn]` component with an associated type that the dyn type leaves out.
//!
//! The dyn-compatible trait `DynTemplateRenderer<Context>` keeps the component's `Output`, and a
//! dyn type must name each associated type of its trait. The field's
//! `Box<dyn DynTemplateRenderer<App>>` omits `Output`, so it fails with `E0191`; writing
//! `dyn DynTemplateRenderer<App, Output = String>` names it.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDyn;
use cgp::prelude::*;
pub trait CanRenderTemplate {
    type Output;
    fn render(&self, template: &str) -> Self::Output;
}
impl<__Context__> CanRenderTemplate for __Context__
where
    __Context__: TemplateRenderer<__Context__>,
{
    type Output = <__Context__ as TemplateRenderer<__Context__>>::Output;
    fn render(&self, template: &str) -> Self::Output {
        <__Context__ as TemplateRenderer<__Context__>>::render(self, template)
    }
}
///Provider trait for [`CanRenderTemplate`]. A provider imports this trait's component key, [`TemplateRendererComponent`], beside it.
pub trait TemplateRenderer<
    __Context__,
>: IsProviderFor<TemplateRendererComponent, __Context__, ()> {
    type Output;
    fn render(__context__: &__Context__, template: &str) -> Self::Output;
}
impl<__Provider__, __Context__> TemplateRenderer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<TemplateRendererComponent>
        + IsProviderFor<TemplateRendererComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TemplateRendererComponent,
    >>::Delegate: TemplateRenderer<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        TemplateRendererComponent,
    >>::Delegate as TemplateRenderer<__Context__>>::Output;
    fn render(__context__: &__Context__, template: &str) -> Self::Output {
        <<__Provider__ as DelegateComponent<
            TemplateRendererComponent,
        >>::Delegate as TemplateRenderer<__Context__>>::render(__context__, template)
    }
}
///Component marker for [`CanRenderTemplate`].
pub struct TemplateRendererComponent;
///Dyn-compatible trait for [`CanRenderTemplate`]. A context stores a value of it in a field and wires [`TemplateRendererComponent`] to `UseDyn`.
pub trait DynTemplateRenderer<__Context__> {
    type Output;
    fn render(&self, __context__: &__Context__, template: &str) -> Self::Output;
}
impl<__Context__, __Provider__> DynTemplateRenderer<__Context__> for AsDyn<__Provider__>
where
    __Provider__: TemplateRenderer<__Context__>,
{
    type Output = <__Provider__ as TemplateRenderer<__Context__>>::Output;
    fn render(&self, __context__: &__Context__, template: &str) -> Self::Output {
        <__Provider__ as TemplateRenderer<__Context__>>::render(__context__, template)
    }
}
impl<__Context__> TemplateRenderer<__Context__> for UseContext
where
    __Context__: CanRenderTemplate,
{
    type Output = <__Context__ as CanRenderTemplate>::Output;
    fn render(__context__: &__Context__, template: &str) -> Self::Output {
        <__Context__ as CanRenderTemplate>::render(__context__, template)
    }
}
impl<__Context__> IsProviderFor<TemplateRendererComponent, __Context__, ()>
for UseContext
where
    __Context__: CanRenderTemplate,
{}
impl<__Context__, __Components__, __Path__> TemplateRenderer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: TemplateRenderer<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as TemplateRenderer<__Context__>>::Output;
    fn render(__context__: &__Context__, template: &str) -> Self::Output {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as TemplateRenderer<__Context__>>::render(__context__, template)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TemplateRendererComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TemplateRendererComponent, __Context__, ()>
        + TemplateRenderer<__Context__>,
{}
impl<__Context__, __Tag__, __Value__, __Dyn__> TemplateRenderer<__Context__>
for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynTemplateRenderer<__Context__>,
{
    type Output = <__Dyn__ as DynTemplateRenderer<__Context__>>::Output;
    fn render(__context__: &__Context__, template: &str) -> Self::Output {
        <__Dyn__ as DynTemplateRenderer<
            __Context__,
        >>::render(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
            template,
        )
    }
}
impl<
    __Context__,
    __Tag__,
    __Value__,
    __Dyn__,
> IsProviderFor<TemplateRendererComponent, __Context__, ()> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynTemplateRenderer<__Context__>,
{}
pub struct App {
    pub renderer: Box<dyn DynTemplateRenderer<App>>,
}
impl HasField<Symbol!("renderer")> for App {
    type Value = Box<dyn DynTemplateRenderer<App>>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("renderer")>,
    ) -> &Self::Value {
        &self.renderer
    }
}
impl HasFieldMut<Symbol!("renderer")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("renderer")>,
    ) -> &mut Self::Value {
        &mut self.renderer
    }
}
impl DelegateComponent<TemplateRendererComponent> for App {
    type Delegate = UseDyn<Symbol!("renderer")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<TemplateRendererComponent, __Context__, __Params__> for App
where
    UseDyn<
        Symbol!("renderer"),
    >: IsProviderFor<TemplateRendererComponent, __Context__, __Params__>,
{}
fn main() {}
