#![feature(prelude_import)]
//! `#[cgp_fn]` functions that call an inner provider without `#[use_provider]`.
//!
//! The tool reports `[CGP-E031]` for both. The impl of a `#[cgp_fn]` has no provider trait to read
//! the context from, so the tool writes the import only for a component without parameters.
//! `doubled_shape_area` gets no help.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
impl<__Context__> CanCalculateArea for __Context__
where
    __Context__: AreaCalculator<__Context__>,
{
    fn area(&self) -> f64 {
        <__Context__ as AreaCalculator<__Context__>>::area(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
>: IsProviderFor<AreaCalculatorComponent, __Context__, ()> {
    fn area(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateArea,
{
    fn area(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateArea>::area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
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
    fn area(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
pub trait CanCalculateShapeArea<Shape> {
    fn shape_area(&self, shape: &Shape) -> f64;
}
impl<__Context__, Shape> CanCalculateShapeArea<Shape> for __Context__
where
    __Context__: ShapeAreaCalculator<__Context__, Shape>,
{
    fn shape_area(&self, shape: &Shape) -> f64 {
        <__Context__ as ShapeAreaCalculator<__Context__, Shape>>::shape_area(self, shape)
    }
}
///Provider trait for [`CanCalculateShapeArea`]. A provider imports this trait's component key, [`ShapeAreaCalculatorComponent`], beside it.
pub trait ShapeAreaCalculator<
    __Context__,
    Shape,
>: IsProviderFor<ShapeAreaCalculatorComponent, __Context__, (Shape)> {
    fn shape_area(__context__: &__Context__, shape: &Shape) -> f64;
}
impl<__Provider__, __Context__, Shape> ShapeAreaCalculator<__Context__, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<ShapeAreaCalculatorComponent>
        + IsProviderFor<ShapeAreaCalculatorComponent, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        ShapeAreaCalculatorComponent,
    >>::Delegate: ShapeAreaCalculator<__Context__, Shape>,
{
    fn shape_area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Provider__ as DelegateComponent<
            ShapeAreaCalculatorComponent,
        >>::Delegate as ShapeAreaCalculator<
            __Context__,
            Shape,
        >>::shape_area(__context__, shape)
    }
}
///Component marker for [`CanCalculateShapeArea`].
pub struct ShapeAreaCalculatorComponent;
impl<__Context__, Shape> ShapeAreaCalculator<__Context__, Shape> for UseContext
where
    __Context__: CanCalculateShapeArea<Shape>,
{
    fn shape_area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Context__ as CanCalculateShapeArea<Shape>>::shape_area(__context__, shape)
    }
}
impl<
    __Context__,
    Shape,
> IsProviderFor<ShapeAreaCalculatorComponent, __Context__, (Shape)> for UseContext
where
    __Context__: CanCalculateShapeArea<Shape>,
{}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> ShapeAreaCalculator<__Context__, Shape> for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: ShapeAreaCalculator<__Context__, Shape>,
{
    fn shape_area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as ShapeAreaCalculator<
            __Context__,
            Shape,
        >>::shape_area(__context__, shape)
    }
}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<ShapeAreaCalculatorComponent, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<ShapeAreaCalculatorComponent, __Context__, (Shape)>
        + ShapeAreaCalculator<__Context__, Shape>,
{}
///The trait for the `doubled_area` operation.
pub trait DoubledArea<Inner> {
    ///The `doubled_area` operation.
    fn doubled_area(&self) -> f64;
}
impl<__Context__, Inner> DoubledArea<Inner> for __Context__ {
    fn doubled_area(&self) -> f64 {
        Inner::area(self) * 2.0
    }
}
///The trait for the `doubled_shape_area` operation.
pub trait DoubledShapeArea<Inner, Shape> {
    ///The `doubled_shape_area` operation.
    fn doubled_shape_area(&self, shape: &Shape) -> f64;
}
impl<__Context__, Inner, Shape> DoubledShapeArea<Inner, Shape> for __Context__ {
    fn doubled_shape_area(&self, shape: &Shape) -> f64 {
        Inner::shape_area(self, shape) * 2.0
    }
}
fn main() {}
