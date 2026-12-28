#![feature(prelude_import)]
//! Checks on an enum whose `#[derive(CgpData)]` was rejected, and on another enum of its name
//! without the derive.
//!
//! `App` checks both, and the tool drops its failure on `shapes::Shape` alone, which the derive's
//! error explains. `Mall` draws over `tiles::Shape`, so its check lacks a trait on each enum. That
//! failure stays whole, since the derive's error explains one of its two causes.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasFields;
use cgp::prelude::*;
pub mod shapes {
    use cgp::prelude::*;
    pub enum Shape {
        Circle(f64),
        Rect { width: f64, height: f64 },
    }
}
pub mod tiles {
    pub enum Shape {
        Circle(f64),
    }
}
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
impl<__Context__, Target: HasFields> Drawer<__Context__, Target> for DrawFields {
    fn draw(__context__: &__Context__, _target: &Target) {}
}
impl<
    __Context__,
    Target: HasFields,
> IsProviderFor<DrawerComponent, __Context__, (Target)> for DrawFields {}
///Provider `DrawFields` for [`Drawer`].
pub struct DrawFields;
impl<__Context__, Frame: HasFields, Target: HasFields> Drawer<__Context__, Target>
for DrawOver<Frame> {
    fn draw(__context__: &__Context__, _target: &Target) {}
}
impl<
    __Context__,
    Frame: HasFields,
    Target: HasFields,
> IsProviderFor<DrawerComponent, __Context__, (Target)> for DrawOver<Frame> {}
///Provider `DrawOver` for [`Drawer`].
pub struct DrawOver<Frame>(pub ::core::marker::PhantomData<Frame>);
pub struct App;
pub struct Mall;
impl DelegateComponent<DrawerComponent> for App {
    type Delegate = DrawFields;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for App
where
    DrawFields: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<DrawerComponent> for Mall {
    type Delegate = DrawOver<tiles::Shape>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for Mall
where
    DrawOver<tiles::Shape>: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<DrawerComponent, shapes::Shape> for App {}
impl __CheckApp<DrawerComponent, tiles::Shape> for App {}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<DrawerComponent, shapes::Shape> for Mall {}
fn main() {}
