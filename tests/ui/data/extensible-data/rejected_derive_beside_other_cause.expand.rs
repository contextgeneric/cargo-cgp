#![feature(prelude_import)]
//! Two checks on an enum whose `#[derive(CgpData)]` was rejected, one of which also lacks a field.
//!
//! The tool drops the failure of `Mall`, whose only cause is the enum's missing `HasFields`. `App`
//! also lacks the field `name`, so its failure stays whole. One of its helps asks for the derive
//! that already failed.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasFields;
use cgp::prelude::*;
pub trait CanDraw<Target> {
    fn draw(&self, target: &Target);
}
impl<__Context__, Target> CanDraw<Target> for __Context__
where
    __Context__: Drawer<__Context__, Target>,
{
    fn draw(&self, target: &Target) {
        <__Context__ as Drawer<__Context__, Target>>::draw(self, target)
    }
}
///Provider trait for [`CanDraw`]. A provider imports this trait's component key, [`DrawerComponent`], beside it.
pub trait Drawer<
    __Context__,
    Target,
>: IsProviderFor<DrawerComponent, __Context__, (Target)> {
    fn draw(__context__: &__Context__, target: &Target);
}
impl<__Provider__, __Context__, Target> Drawer<__Context__, Target> for __Provider__
where
    __Provider__: DelegateComponent<DrawerComponent>
        + IsProviderFor<DrawerComponent, __Context__, (Target)>,
    <__Provider__ as DelegateComponent<
        DrawerComponent,
    >>::Delegate: Drawer<__Context__, Target>,
{
    fn draw(__context__: &__Context__, target: &Target) {
        <<__Provider__ as DelegateComponent<
            DrawerComponent,
        >>::Delegate as Drawer<__Context__, Target>>::draw(__context__, target)
    }
}
///Component marker for [`CanDraw`].
pub struct DrawerComponent;
impl<__Context__, Target> Drawer<__Context__, Target> for UseContext
where
    __Context__: CanDraw<Target>,
{
    fn draw(__context__: &__Context__, target: &Target) {
        <__Context__ as CanDraw<Target>>::draw(__context__, target)
    }
}
impl<__Context__, Target> IsProviderFor<DrawerComponent, __Context__, (Target)>
for UseContext
where
    __Context__: CanDraw<Target>,
{}
impl<__Context__, Target, __Components__, __Path__> Drawer<__Context__, Target>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Target)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Target)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Target)>>::Output,
    >>::Delegate: Drawer<__Context__, Target>,
{
    fn draw(__context__: &__Context__, target: &Target) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Target)>>::Output,
        >>::Delegate as Drawer<__Context__, Target>>::draw(__context__, target)
    }
}
impl<
    __Context__,
    Target,
    __Components__,
    __Path__,
> IsProviderFor<DrawerComponent, __Context__, (Target)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Target)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Target)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Target)>>::Output,
    >>::Delegate: IsProviderFor<DrawerComponent, __Context__, (Target)>
        + Drawer<__Context__, Target>,
{}
pub struct Circle;
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
}
impl<__Context__, Target: HasFields> Drawer<__Context__, Target> for DrawWithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn draw(__context__: &__Context__, _target: &Target) {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        let _ = name;
    }
}
impl<
    __Context__,
    Target: HasFields,
> IsProviderFor<DrawerComponent, __Context__, (Target)> for DrawWithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `DrawWithName` for [`Drawer`].
pub struct DrawWithName;
impl<__Context__, Target: HasFields> Drawer<__Context__, Target> for DrawFields {
    fn draw(__context__: &__Context__, _target: &Target) {}
}
impl<
    __Context__,
    Target: HasFields,
> IsProviderFor<DrawerComponent, __Context__, (Target)> for DrawFields {}
///Provider `DrawFields` for [`Drawer`].
pub struct DrawFields;
pub struct App {
    pub title: String,
}
impl HasField<Symbol!("title")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl HasFieldMut<Symbol!("title")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &mut Self::Value {
        &mut self.title
    }
}
pub struct Mall {
    pub title: String,
}
impl HasField<Symbol!("title")> for Mall {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl HasFieldMut<Symbol!("title")> for Mall {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &mut Self::Value {
        &mut self.title
    }
}
impl DelegateComponent<DrawerComponent> for App {
    type Delegate = DrawWithName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for App
where
    DrawWithName: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<DrawerComponent> for Mall {
    type Delegate = DrawFields;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for Mall
where
    DrawFields: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<DrawerComponent, Shape> for App {}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<DrawerComponent, Shape> for Mall {}
fn main() {}
