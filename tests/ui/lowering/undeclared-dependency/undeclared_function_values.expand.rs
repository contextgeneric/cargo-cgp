#![feature(prelude_import)]
//! More bodies that use an undeclared trait's function, or an inner provider's, as a value.
//!
//! `wave` binds `Self::greet` to a variable, and `CountGreets` passes it on in a closure.
//! `SumShapes` never says which `Shape` its inner provider is for, so the help on `Inner` leaves it
//! for the reader. In `wave_twice`, one macro writes a value and a call at one place, which give
//! one error.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u32;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u32 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
pub trait CanCount {
    fn count(&self) -> u32;
}
impl<__Context__> CanCount for __Context__
where
    __Context__: Counter<__Context__>,
{
    fn count(&self) -> u32 {
        <__Context__ as Counter<__Context__>>::count(self)
    }
}
///Provider trait for [`CanCount`]. A provider imports this trait's component key, [`CounterComponent`], beside it.
pub trait Counter<__Context__>: IsProviderFor<CounterComponent, __Context__, ()> {
    fn count(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Counter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CounterComponent>
        + IsProviderFor<CounterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CounterComponent,
    >>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
///Component marker for [`CanCount`].
pub struct CounterComponent;
impl<__Context__> Counter<__Context__> for UseContext
where
    __Context__: CanCount,
{
    fn count(__context__: &__Context__) -> u32 {
        <__Context__ as CanCount>::count(__context__)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for UseContext
where
    __Context__: CanCount,
{}
impl<__Context__, __Components__, __Path__> Counter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CounterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CounterComponent, __Context__, ()>
        + Counter<__Context__>,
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
///The trait for the `wave` operation.
pub trait Wave {
    ///The `wave` operation.
    fn wave(&self) -> u32;
}
impl<__Context__> Wave for __Context__ {
    fn wave(&self) -> u32 {
        let greet = Self::greet;
        greet(self)
    }
}
impl<__Context__> Counter<__Context__> for CountGreets {
    fn count(__context__: &__Context__) -> u32 {
        let run = || Some(__context__).map(__Context__::greet);
        run().unwrap_or(0)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for CountGreets {}
///Provider `CountGreets` for [`Counter`].
pub struct CountGreets;
impl<__Context__, Shape, Inner> AreaCalculator<__Context__, Vec<Shape>>
for SumShapes<Inner> {
    fn area(__context__: &__Context__, shapes: &Vec<Shape>) -> f64 {
        let area = Inner::area;
        shapes.iter().map(|shape| area(__context__, shape)).sum()
    }
}
impl<
    __Context__,
    Shape,
    Inner,
> IsProviderFor<AreaCalculatorComponent, __Context__, (Vec<Shape>)>
for SumShapes<Inner> {}
///Provider `SumShapes` for [`AreaCalculator`].
pub struct SumShapes<Inner>(pub ::core::marker::PhantomData<Inner>);
macro_rules! greet_by_value_and_call {
    ($context:expr, $name:ident) => {
        { let greet = Self::$name; greet($context) + $context .$name () }
    };
}
///The trait for the `wave_twice` operation.
pub trait WaveTwice {
    ///The `wave_twice` operation.
    fn wave_twice(&self) -> u32;
}
impl<__Context__> WaveTwice for __Context__ {
    fn wave_twice(&self) -> u32 {
        {
            let greet = Self::greet;
            greet(self) + self.greet()
        }
    }
}
fn main() {}
