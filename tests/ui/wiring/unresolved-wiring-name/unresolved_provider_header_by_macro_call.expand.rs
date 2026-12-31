#![feature(prelude_import)]
//! A header that a macro of the program writes, whose derived name does not resolve.
//!
//! The provider is an argument of the macro, and the `#[cgp_impl]` that takes it stands in the
//! macro's body. The help shows that attribute, with the key after the provider.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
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
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaKey`], beside it.
pub trait AreaCalculator<__Context__>: IsProviderFor<AreaKey, __Context__, ()> {
    fn area(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaKey> + IsProviderFor<AreaKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<AreaKey>>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaKey,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaKey;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateArea,
{
    fn area(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateArea>::area(__context__)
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
    fn area(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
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
macro_rules! provide {
    ($provider:ident) => {
        #[cgp_impl(new $provider)] impl AreaCalculator { fn area(& self) -> f64 { 1.0 } }
    };
}
impl<__Context__> AreaCalculator<__Context__> for UnitArea {
    fn area(__context__: &__Context__) -> f64 {
        1.0
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UnitArea {}
///Provider `UnitArea` for [`AreaCalculator`].
pub struct UnitArea;
fn main() {}
