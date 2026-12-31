#![feature(prelude_import)]
//! Provider headers whose derived component name is another struct, which takes a lifetime.
//!
//! The keys are `TextKey<'a>` and `AreaKey<Shape>`, and the program declares structs of the two
//! derived names. rustc reports the missing lifetime of such a struct as an `E0726` on the trait's
//! name, and the missing `IsProviderFor` impl for the real key as an `E0277`. Both follow from the
//! derived name, so each header gives one `[CGP-E070]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, source: &'a str) -> &'a str {
        <__Context__ as Reader<'a, __Context__>>::read(self, source)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`TextKey`], beside it.
pub trait Reader<'a, __Context__>: IsProviderFor<TextKey<'a>, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<TextKey<'a>>
        + IsProviderFor<TextKey<'a>, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<TextKey<'a>>>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <<__Provider__ as DelegateComponent<
            TextKey<'a>,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
    }
}
///Component marker for [`CanRead`].
pub struct TextKey<'a>(pub ::core::marker::PhantomData<Life<'a>>);
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <__Context__ as CanRead<'a>>::read(__context__, source)
    }
}
impl<'a, __Context__> IsProviderFor<TextKey<'a>, __Context__, (Life<'a>)> for UseContext
where
    __Context__: CanRead<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Reader<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TextKey<'a>, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{}
pub struct ReaderComponent<'b>(pub &'b str);
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}
impl<__Context__, Shape> CanCalculateArea<Shape> for __Context__
where
    __Context__: AreaCalculator<__Context__, Shape>,
{
    fn area(&self, shape: &Shape) -> f64 {
        <__Context__ as AreaCalculator<__Context__, Shape>>::area(self, shape)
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
        <<__Provider__ as DelegateComponent<
            AreaKey<Shape>,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaKey<Shape>(pub ::core::marker::PhantomData<Shape>);
impl<__Context__, Shape> AreaCalculator<__Context__, Shape> for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Context__ as CanCalculateArea<Shape>>::area(__context__, shape)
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
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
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
pub struct AreaCalculatorComponent<'b, Unit>(pub &'b Unit);
pub struct Square {
    pub side: f64,
}
impl<'a, __Context__> Reader<'a, __Context__> for ReadText {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        source
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
for ReadText {}
///Provider `ReadText` for [`Reader`].
pub struct ReadText;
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
