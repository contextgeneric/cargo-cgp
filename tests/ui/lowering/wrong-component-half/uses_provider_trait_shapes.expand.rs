#![feature(prelude_import)]
//! Provider traits as dependencies of the context, in each construct and with each count of
//! arguments.
//!
//! `second_of_two` names its provider trait second, with an associated type that the help keeps.
//! `#[uses]` on a `#[cgp_module]` and a bound that the program writes on `Self` make the same
//! mistake, so each is `[CGP-E037]`. The dependency of `too_many` has more arguments than a
//! forgotten context explains, which is an arity mistake of the program's own. The header of
//! `GreetExplicit` names its context, so the tool does not know the bound as one of `#[uses]`. Both
//! keep rustc's `E0107`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
    Shape,
>: IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)> {
    fn area(__context__: &__Context__, shape: &Shape) -> f64;
}
impl<__Provider__, __Context__, Shape> AreaCalculator<__Context__, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__, Shape> AreaCalculator<__Context__, Shape> for UseContext
where
    __Context__: CanCalculateArea<Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <__Context__ as CanCalculateArea<Shape>>::area(__context__, shape)
    }
}
impl<__Context__, Shape> IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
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
> IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, (Shape)>
        + AreaCalculator<__Context__, Shape>,
{}
pub trait CanMap<Input> {
    type Output;
    fn map(&self, input: Input) -> Self::Output;
}
impl<__Context__, Input> CanMap<Input> for __Context__
where
    __Context__: Mapper<__Context__, Input>,
{
    type Output = <__Context__ as Mapper<__Context__, Input>>::Output;
    fn map(&self, input: Input) -> Self::Output {
        <__Context__ as Mapper<__Context__, Input>>::map(self, input)
    }
}
///Provider trait for [`CanMap`]. A provider imports this trait's component key, [`MapperComponent`], beside it.
pub trait Mapper<
    __Context__,
    Input,
>: IsProviderFor<MapperComponent, __Context__, (Input)> {
    type Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output;
}
impl<__Provider__, __Context__, Input> Mapper<__Context__, Input> for __Provider__
where
    __Provider__: DelegateComponent<MapperComponent>
        + IsProviderFor<MapperComponent, __Context__, (Input)>,
    <__Provider__ as DelegateComponent<
        MapperComponent,
    >>::Delegate: Mapper<__Context__, Input>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MapperComponent,
    >>::Delegate as Mapper<__Context__, Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Provider__ as DelegateComponent<
            MapperComponent,
        >>::Delegate as Mapper<__Context__, Input>>::map(__context__, input)
    }
}
///Component marker for [`CanMap`].
pub struct MapperComponent;
impl<__Context__, Input> Mapper<__Context__, Input> for UseContext
where
    __Context__: CanMap<Input>,
{
    type Output = <__Context__ as CanMap<Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <__Context__ as CanMap<Input>>::map(__context__, input)
    }
}
impl<__Context__, Input> IsProviderFor<MapperComponent, __Context__, (Input)>
for UseContext
where
    __Context__: CanMap<Input>,
{}
impl<__Context__, Input, __Components__, __Path__> Mapper<__Context__, Input>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: Mapper<__Context__, Input>,
{
    type Output = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate as Mapper<__Context__, Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Input)>>::Output,
        >>::Delegate as Mapper<__Context__, Input>>::map(__context__, input)
    }
}
impl<
    __Context__,
    Input,
    __Components__,
    __Path__,
> IsProviderFor<MapperComponent, __Context__, (Input)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: IsProviderFor<MapperComponent, __Context__, (Input)>
        + Mapper<__Context__, Input>,
{}
///The trait for the `second_of_two` operation.
pub trait SecondOfTwo {
    ///The `second_of_two` operation.
    fn second_of_two(&self);
}
impl<__Context__> SecondOfTwo for __Context__
where
    Self: CanGreet + Mapper<u8, Output = u16>,
{
    fn second_of_two(&self) {}
}
mod greetings {
    use super::Greeter;
    ///The trait for the `greetings` module.
    pub trait Greetings {
        ///The `hail` operation.
        fn hail(&self);
    }
    impl<__Context__> Greetings for __Context__
    where
        Self: Greeter,
    {
        fn hail(&self) {}
    }
}
pub use greetings::*;
///The trait for the `written_bound` operation.
pub trait WrittenBound {
    ///The `written_bound` operation.
    fn written_bound(&self);
}
impl<__Context__> WrittenBound for __Context__
where
    Self: Greeter,
{
    fn written_bound(&self) {}
}
///The trait for the `too_many` operation.
pub trait TooMany {
    ///The `too_many` operation.
    fn too_many(&self);
}
impl<__Context__> TooMany for __Context__
where
    Self: AreaCalculator<u8, u16, u32>,
{
    fn too_many(&self) {}
}
impl<Context> Greeter<Context> for GreetExplicit
where
    Context: AreaCalculator,
{
    fn greet(__context__: &Context) {}
}
impl<Context> IsProviderFor<GreeterComponent, Context, ()> for GreetExplicit
where
    Context: AreaCalculator,
{}
///Provider `GreetExplicit` for [`Greeter`].
pub struct GreetExplicit;
fn main() {}
