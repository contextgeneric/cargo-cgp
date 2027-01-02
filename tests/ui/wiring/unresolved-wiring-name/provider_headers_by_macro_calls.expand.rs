#![feature(prelude_import)]
//! Provider headers that macros of the program write, each deriving a name that is not its key.
//!
//! Every call of a macro writes its header at one place, and each error is about the header of its
//! own call. `area_and_size!` gives the headers of two components, whose keys are `AreaKey` and
//! `SizeKey`. `for_shape!` gives two headers of one component, whose key takes the shape, and each
//! help writes the shape of its call. `by_impl!` passes the provider to a `#[cgp_impl]`. The help
//! shows each attribute as the macro has it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateArea {
    fn compute(&self) -> f64;
}
impl<__Context__> CanCalculateArea for __Context__
where
    __Context__: AreaCalculator<__Context__>,
{
    fn compute(&self) -> f64 {
        <__Context__ as AreaCalculator<__Context__>>::compute(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaKey`], beside it.
pub trait AreaCalculator<__Context__>: IsProviderFor<AreaKey, __Context__, ()> {
    fn compute(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaKey> + IsProviderFor<AreaKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<AreaKey>>::Delegate: AreaCalculator<__Context__>,
{
    fn compute(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaKey,
        >>::Delegate as AreaCalculator<__Context__>>::compute(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaKey;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateArea,
{
    fn compute(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateArea>::compute(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaKey, __Context__, ()> for UseContext
where
    __Context__: CanCalculateArea,
{}
impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn compute(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::compute(__context__)
    }
}
impl<__Context__, __Components__, __Path__> IsProviderFor<AreaKey, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaKey, __Context__, ()> + AreaCalculator<__Context__>,
{}
pub trait CanCalculateSize {
    fn compute(&self) -> f64;
}
impl<__Context__> CanCalculateSize for __Context__
where
    __Context__: SizeCalculator<__Context__>,
{
    fn compute(&self) -> f64 {
        <__Context__ as SizeCalculator<__Context__>>::compute(self)
    }
}
///Provider trait for [`CanCalculateSize`]. A provider imports this trait's component key, [`SizeKey`], beside it.
pub trait SizeCalculator<__Context__>: IsProviderFor<SizeKey, __Context__, ()> {
    fn compute(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> SizeCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<SizeKey> + IsProviderFor<SizeKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<SizeKey>>::Delegate: SizeCalculator<__Context__>,
{
    fn compute(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            SizeKey,
        >>::Delegate as SizeCalculator<__Context__>>::compute(__context__)
    }
}
///Component marker for [`CanCalculateSize`].
pub struct SizeKey;
impl<__Context__> SizeCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateSize,
{
    fn compute(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateSize>::compute(__context__)
    }
}
impl<__Context__> IsProviderFor<SizeKey, __Context__, ()> for UseContext
where
    __Context__: CanCalculateSize,
{}
impl<__Context__, __Components__, __Path__> SizeCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: SizeCalculator<__Context__>,
{
    fn compute(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as SizeCalculator<__Context__>>::compute(__context__)
    }
}
impl<__Context__, __Components__, __Path__> IsProviderFor<SizeKey, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SizeKey, __Context__, ()> + SizeCalculator<__Context__>,
{}
pub struct AreaCalculatorComponent;
pub struct SizeCalculatorComponent;
pub struct Fixed<T>(pub T);
macro_rules! area_and_size {
    ($provider_trait:ident, $value:ty) => {
        #[cgp_provider] impl < Context > $provider_trait < Context > for Fixed <$value >
        { fn compute(_context : & Context) -> f64 { 1.0 } }
    };
}
impl<Context> AreaCalculator<Context> for Fixed<u8> {
    fn compute(_context: &Context) -> f64 {
        1.0
    }
}
impl<Context> IsProviderFor<AreaCalculatorComponent, Context, ()> for Fixed<u8> {}
impl<Context> SizeCalculator<Context> for Fixed<u16> {
    fn compute(_context: &Context) -> f64 {
        1.0
    }
}
impl<Context> IsProviderFor<SizeCalculatorComponent, Context, ()> for Fixed<u16> {}
pub trait CanDraw<Shape> {
    fn draw(&self, shape: &Shape);
}
impl<__Context__, Shape> CanDraw<Shape> for __Context__
where
    __Context__: Drawer<__Context__, Shape>,
{
    fn draw(&self, shape: &Shape) {
        <__Context__ as Drawer<__Context__, Shape>>::draw(self, shape)
    }
}
///Provider trait for [`CanDraw`]. A provider imports this trait's component key, [`DrawerComponent`], beside it.
pub trait Drawer<
    __Context__,
    Shape,
>: IsProviderFor<DrawerComponent<Shape>, __Context__, (Shape)> {
    fn draw(__context__: &__Context__, shape: &Shape);
}
impl<__Provider__, __Context__, Shape> Drawer<__Context__, Shape> for __Provider__
where
    __Provider__: DelegateComponent<DrawerComponent<Shape>>
        + IsProviderFor<DrawerComponent<Shape>, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        DrawerComponent<Shape>,
    >>::Delegate: Drawer<__Context__, Shape>,
{
    fn draw(__context__: &__Context__, shape: &Shape) {
        <<__Provider__ as DelegateComponent<
            DrawerComponent<Shape>,
        >>::Delegate as Drawer<__Context__, Shape>>::draw(__context__, shape)
    }
}
///Component marker for [`CanDraw`].
pub struct DrawerComponent<Shape>(pub ::core::marker::PhantomData<Shape>);
impl<__Context__, Shape> Drawer<__Context__, Shape> for UseContext
where
    __Context__: CanDraw<Shape>,
{
    fn draw(__context__: &__Context__, shape: &Shape) {
        <__Context__ as CanDraw<Shape>>::draw(__context__, shape)
    }
}
impl<__Context__, Shape> IsProviderFor<DrawerComponent<Shape>, __Context__, (Shape)>
for UseContext
where
    __Context__: CanDraw<Shape>,
{}
impl<__Context__, Shape, __Components__, __Path__> Drawer<__Context__, Shape>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: Drawer<__Context__, Shape>,
{
    fn draw(__context__: &__Context__, shape: &Shape) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as Drawer<__Context__, Shape>>::draw(__context__, shape)
    }
}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<DrawerComponent<Shape>, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<DrawerComponent<Shape>, __Context__, (Shape)>
        + Drawer<__Context__, Shape>,
{}
pub struct Square;
pub struct Circle;
macro_rules! for_shape {
    ($shape:ty) => {
        #[cgp_provider] impl < Context > Drawer < Context, $shape > for Fixed <$shape > {
        fn draw(_context : & Context, _shape : &$shape) {} }
    };
}
impl<Context> Drawer<Context, Square> for Fixed<Square> {
    fn draw(_context: &Context, _shape: &Square) {}
}
impl<Context> IsProviderFor<DrawerComponent, Context, (Square)> for Fixed<Square> {}
impl<Context> Drawer<Context, Circle> for Fixed<Circle> {
    fn draw(_context: &Context, _shape: &Circle) {}
}
impl<Context> IsProviderFor<DrawerComponent, Context, (Circle)> for Fixed<Circle> {}
macro_rules! by_impl {
    ($provider:ident) => {
        #[cgp_impl(new $provider)] impl AreaCalculator { fn compute(& self) -> f64 { 2.0
        } }
    };
}
impl<__Context__> AreaCalculator<__Context__> for One {
    fn compute(__context__: &__Context__) -> f64 {
        2.0
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for One {}
///Provider `One` for [`AreaCalculator`].
pub struct One;
impl<__Context__> AreaCalculator<__Context__> for Two {
    fn compute(__context__: &__Context__) -> f64 {
        2.0
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for Two {}
///Provider `Two` for [`AreaCalculator`].
pub struct Two;
pub trait CanWave {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaveKey`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaveKey, __Context__, ()> {
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WaveKey> + IsProviderFor<WaveKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaveKey>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WaveKey,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaveKey;
impl<__Context__> Waver<__Context__> for UseContext
where
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaveKey, __Context__, ()> for UseContext
where
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<__Context__, __Components__, __Path__> IsProviderFor<WaveKey, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaveKey, __Context__, ()> + Waver<__Context__>,
{}
macro_rules! by_named_impl {
    ($provider:ident, $key:ident) => {
        #[cgp_impl(new $provider : $key)] impl Waver { fn wave(& self) {} }
    };
}
impl<__Context__> Waver<__Context__> for WaveOnce {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WaveKey, __Context__, ()> for WaveOnce {}
///Provider `WaveOnce` for [`Waver`].
pub struct WaveOnce;
fn main() {}
