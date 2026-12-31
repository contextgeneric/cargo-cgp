#![feature(prelude_import)]
//! Functions of a `#[cgp_module]` that call undeclared traits.
//!
//! The tool reports `[CGP-E030]` in a public function, in a private one, whose impl is another one,
//! and for a parameter of type `&Self`, which it reads as the context. `tripled` calls the private
//! function, which needs no declaration.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_count` operation.
pub trait GetCount {
    ///The `get_count` operation.
    fn get_count(&self) -> u64;
}
impl<__Context__> GetCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn get_count(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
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
mod counts {
    use super::{CanCalculateArea, GetCount};
    ///The trait for the `counts` module.
    pub trait Counts {
        ///The `doubled` operation.
        fn doubled(&self) -> u64;
        ///The `tripled` operation.
        fn tripled(&self) -> u64;
        ///The `of_context` operation.
        fn of_context(context: &Self) -> f64;
    }
    impl<__Context__> Counts for __Context__ {
        fn doubled(&self) -> u64 {
            self.get_count() * 2
        }
        fn tripled(&self) -> u64 {
            self.scaled(3)
        }
        fn of_context(context: &Self) -> f64 {
            context.area()
        }
    }
    ///The private functions of the `counts` module.
    trait __CountsPrivate: Counts {
        ///The `scaled` operation.
        fn scaled(&self, scale: u64) -> u64;
    }
    impl<__Context__> __CountsPrivate for __Context__ {
        fn scaled(&self, scale: u64) -> u64 {
            self.get_count() * scale
        }
    }
}
pub use counts::*;
fn main() {}
