#![feature(prelude_import)]
//! An entry without the segment for `Style`, where another table keys the same shape under a
//! concrete `Style`.
//!
//! `App` and `Canvas<u8>` each wire `@DrawerComponent.Circle`, which lacks the segment. A generic
//! key `@DrawerComponent.<Style> Style.Circle` would overlap an entry
//! `@DrawerComponent.Bold.Circle` of the same table. `Other` and `Canvas<u16>` wire that entry,
//! which touches neither `App` nor `Canvas<u8>`, so the `help` for each writes the generic key.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
use cgp::prelude::*;
pub trait CanDraw<Style, Shape> {
    fn draw(&self, style: PhantomData<Style>, shape: Shape);
}
impl<__Context__, Style, Shape> CanDraw<Style, Shape> for __Context__
where
    __Context__: Drawer<__Context__, Style, Shape>,
{
    fn draw(&self, style: PhantomData<Style>, shape: Shape) {
        <__Context__ as Drawer<__Context__, Style, Shape>>::draw(self, style, shape)
    }
}
///Provider trait for [`CanDraw`]. A provider imports this trait's component key, [`DrawerComponent`], beside it.
pub trait Drawer<
    __Context__,
    Style,
    Shape,
>: IsProviderFor<DrawerComponent, __Context__, (Style, Shape)> {
    fn draw(__context__: &__Context__, style: PhantomData<Style>, shape: Shape);
}
impl<__Provider__, __Context__, Style, Shape> Drawer<__Context__, Style, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<DrawerComponent>
        + IsProviderFor<DrawerComponent, __Context__, (Style, Shape)>,
    <__Provider__ as DelegateComponent<
        DrawerComponent,
    >>::Delegate: Drawer<__Context__, Style, Shape>,
{
    fn draw(__context__: &__Context__, style: PhantomData<Style>, shape: Shape) {
        <<__Provider__ as DelegateComponent<
            DrawerComponent,
        >>::Delegate as Drawer<
            __Context__,
            Style,
            Shape,
        >>::draw(__context__, style, shape)
    }
}
///Component marker for [`CanDraw`].
pub struct DrawerComponent;
impl<__Context__, Style, Shape> Drawer<__Context__, Style, Shape> for UseContext
where
    __Context__: CanDraw<Style, Shape>,
{
    fn draw(__context__: &__Context__, style: PhantomData<Style>, shape: Shape) {
        <__Context__ as CanDraw<Style, Shape>>::draw(__context__, style, shape)
    }
}
impl<
    __Context__,
    Style,
    Shape,
> IsProviderFor<DrawerComponent, __Context__, (Style, Shape)> for UseContext
where
    __Context__: CanDraw<Style, Shape>,
{}
impl<
    __Context__,
    Style,
    Shape,
    __Components__,
    __Path__,
> Drawer<__Context__, Style, Shape> for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Style.Shape)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Style.Shape)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Style.Shape)>>::Output,
    >>::Delegate: Drawer<__Context__, Style, Shape>,
{
    fn draw(__context__: &__Context__, style: PhantomData<Style>, shape: Shape) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Style.Shape)>>::Output,
        >>::Delegate as Drawer<
            __Context__,
            Style,
            Shape,
        >>::draw(__context__, style, shape)
    }
}
impl<
    __Context__,
    Style,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<DrawerComponent, __Context__, (Style, Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Style.Shape)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Style.Shape)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Style.Shape)>>::Output,
    >>::Delegate: IsProviderFor<DrawerComponent, __Context__, (Style, Shape)>
        + Drawer<__Context__, Style, Shape>,
{}
impl<__Context__, Style, Shape> Drawer<__Context__, Style, Shape> for DrawAny {
    fn draw(__context__: &__Context__, _style: PhantomData<Style>, _shape: Shape) {}
}
impl<
    __Context__,
    Style,
    Shape,
> IsProviderFor<DrawerComponent, __Context__, (Style, Shape)> for DrawAny {}
///Provider `DrawAny` for [`Drawer`].
pub struct DrawAny;
pub struct Thin;
pub struct Bold;
pub struct Circle;
pub struct App;
impl DelegateComponent<DrawerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@DrawerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@DrawerComponent),
    >: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>> for App {
    type Delegate = DrawAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    DrawAny: IsProviderFor<
        PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Other;
impl DelegateComponent<DrawerComponent> for Other {
    type Delegate = RedirectLookup<Other, Path!(@DrawerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for Other
where
    RedirectLookup<
        Other,
        Path!(@DrawerComponent),
    >: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
> for Other {
    type Delegate = DrawAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Other
where
    DrawAny: IsProviderFor<
        PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Canvas<T>(pub PhantomData<T>);
impl DelegateComponent<DrawerComponent> for Canvas<u8> {
    type Delegate = RedirectLookup<Canvas<u8>, Path!(@DrawerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for Canvas<u8>
where
    RedirectLookup<
        Canvas<u8>,
        Path!(@DrawerComponent),
    >: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>>
for Canvas<u8> {
    type Delegate = DrawAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>,
    __Context__,
    __Params__,
> for Canvas<u8>
where
    DrawAny: IsProviderFor<
        PathCons<DrawerComponent, PathCons<Circle, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<DrawerComponent> for Canvas<u16> {
    type Delegate = RedirectLookup<Canvas<u16>, Path!(@DrawerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DrawerComponent, __Context__, __Params__> for Canvas<u16>
where
    RedirectLookup<
        Canvas<u16>,
        Path!(@DrawerComponent),
    >: IsProviderFor<DrawerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
> for Canvas<u16> {
    type Delegate = DrawAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Canvas<u16>
where
    DrawAny: IsProviderFor<
        PathCons<DrawerComponent, PathCons<Bold, PathCons<Circle, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<DrawerComponent, (Thin, Circle)> for App {}
trait __CheckCanvas<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckCanvas<DrawerComponent, (Thin, Circle)> for Canvas<u8> {}
fn main() {}
