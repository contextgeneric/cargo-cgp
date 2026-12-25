#![feature(prelude_import)]
//! A provider header whose derived component name is another struct of the program.
//!
//! The component's key is `AreaKey<Shape>`, and the header `impl AreaCalculator<Square>` derives
//! the name `AreaCalculatorComponent`. The program declares a struct of that name, which takes a
//! parameter and is no component. rustc reports the missing parameter as an `E0107`. The tool
//! rewords such an error only when the struct is the component's key, so rustc's text stays.
//! rustc's second error names `AreaKey<Square>` inside an `IsProviderFor` bound. Nothing says that
//! the attribute should name that key, as `#[cgp_impl(new SquareArea: AreaKey<Square>)]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}
impl<__Context__, Shape> CanCalculateArea<Shape> for __Context__
where
    __Context__: AreaCalculator<__Context__, Shape>,
{
    fn area(&self, shape: &Shape) -> f64 {
        __Context__::area(self, shape)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaKey`], beside it.
pub trait AreaCalculator<
    __Context__,
    Shape,
>: IsProviderFor<AreaKey<Shape>, __Context__, (Shape)> {
    fn area(__context__: &__Context__, shape: &Shape) -> f64;
}
impl<__Provider__, __Context__, Shape> AreaCalculator<__Context__, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<AreaKey<Shape>>
        + IsProviderFor<AreaKey<Shape>, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        AreaKey<Shape>,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Provider__ as DelegateComponent<
            AreaKey<Shape>,
        >>::Delegate::area(__context__, shape)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaKey<Shape>(pub ::core::marker::PhantomData<Shape>);
impl<__Context__, Shape> AreaCalculator<__Context__, Shape> for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        __Context__::area(__context__, shape)
    }
}
impl<__Context__, Shape> IsProviderFor<AreaKey<Shape>, __Context__, (Shape)>
for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{}
impl<__Context__, Shape, __Components__, __Path__> AreaCalculator<__Context__, Shape>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate::area(__context__, shape)
    }
}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<AreaKey<Shape>, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<AreaKey<Shape>, __Context__, (Shape)>
        + AreaCalculator<__Context__, Shape>,
{}
pub struct AreaCalculatorComponent<Unit>(pub PhantomData<Unit>);
pub struct Square {
    pub side: f64,
}
impl<__Context__> AreaCalculator<__Context__, Square> for SquareArea {
    fn area(__context__: &__Context__, shape: &Square) -> f64 {
        shape.side * shape.side
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, (Square)>
for SquareArea {}
///Provider `SquareArea` for [`AreaCalculator`].
pub struct SquareArea;
fn main() {}
