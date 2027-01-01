#![feature(prelude_import)]
//! A foreign `#[use_type(HasScalarType.Scalar in Types)]` import adds `Types: HasScalarType`
//! to the generated trait, so naming the component for a `Types` that does not implement
//! `HasScalarType` is rejected by the compiler.
//!
//! The bound keeps `NoScalar` from slipping through and failing much later, or not at all if
//! the abstract type goes unused. CGP emits the bound and defers the check to `rustc`, which
//! reports the missing `NoScalar: HasScalarType` at the use site.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md and
//! cgp-knowledge-base/cgp/errors/checks/check-trait-failure.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasScalarType {
    type Scalar;
}
impl<__Context__> HasScalarType for __Context__
where
    __Context__: ScalarTypeProvider<__Context__>,
{
    type Scalar = <__Context__ as ScalarTypeProvider<__Context__>>::Scalar;
}
///Provider trait for [`HasScalarType`]. A provider imports this trait's component key, [`ScalarTypeProviderComponent`], beside it.
pub trait ScalarTypeProvider<
    __Context__,
>: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()> {
    type Scalar;
}
impl<__Provider__, __Context__> ScalarTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ScalarTypeProviderComponent>
        + IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ScalarTypeProviderComponent,
    >>::Delegate: ScalarTypeProvider<__Context__>,
{
    type Scalar = <<__Provider__ as DelegateComponent<
        ScalarTypeProviderComponent,
    >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
}
mod __has_scalar_type {
    ///Component marker for [`HasScalarType`](super::HasScalarType).
    pub struct ScalarTypeProviderComponent;
    ///The short name of the key of [`HasScalarType`](super::HasScalarType), for a `type` statement.
    pub mod scalar_type_provider {
        ///The short name of [`ScalarTypeProviderComponent`](super::ScalarTypeProviderComponent), for a `type` statement.
        pub type Scalar = super::ScalarTypeProviderComponent;
    }
}
pub use __has_scalar_type::ScalarTypeProviderComponent;
pub use __has_scalar_type::scalar_type_provider;
impl IsTypeComponent for scalar_type_provider::Scalar {}
impl<__Context__> ScalarTypeProvider<__Context__> for UseContext
where
    __Context__: HasScalarType,
{
    type Scalar = <__Context__ as HasScalarType>::Scalar;
}
impl<__Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasScalarType,
{}
impl<__Context__, __Components__, __Path__> ScalarTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: ScalarTypeProvider<__Context__>,
{
    type Scalar = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        + ScalarTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> ScalarTypeProvider<__Context__> for UseType<__Type__> {
    type Scalar = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> ScalarTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        ScalarTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Scalar = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        ScalarTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub trait CanCalculateArea<Types>
where
    Types: HasScalarType,
{
    fn area(&self) -> <Types as HasScalarType>::Scalar;
}
impl<__Context__, Types> CanCalculateArea<Types> for __Context__
where
    Types: HasScalarType,
    __Context__: AreaCalculator<__Context__, Types>,
{
    fn area(&self) -> <Types as HasScalarType>::Scalar {
        <__Context__ as AreaCalculator<__Context__, Types>>::area(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
    Types,
>: IsProviderFor<AreaCalculatorComponent, __Context__, (Types)>
where
    Types: HasScalarType,
{
    fn area(__context__: &__Context__) -> <Types as HasScalarType>::Scalar;
}
impl<__Provider__, __Context__, Types> AreaCalculator<__Context__, Types>
for __Provider__
where
    Types: HasScalarType,
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, (Types)>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__, Types>,
{
    fn area(__context__: &__Context__) -> <Types as HasScalarType>::Scalar {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__, Types>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__, Types> AreaCalculator<__Context__, Types> for UseContext
where
    Types: HasScalarType,
    __Context__: CanCalculateArea<Types>,
{
    fn area(__context__: &__Context__) -> <Types as HasScalarType>::Scalar {
        <__Context__ as CanCalculateArea<Types>>::area(__context__)
    }
}
impl<__Context__, Types> IsProviderFor<AreaCalculatorComponent, __Context__, (Types)>
for UseContext
where
    Types: HasScalarType,
    __Context__: CanCalculateArea<Types>,
{}
impl<__Context__, Types, __Components__, __Path__> AreaCalculator<__Context__, Types>
for RedirectLookup<__Components__, __Path__>
where
    Types: HasScalarType,
    __Path__: ConcatPath<Path!(@Types)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Types)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Types)>>::Output,
    >>::Delegate: AreaCalculator<__Context__, Types>,
{
    fn area(__context__: &__Context__) -> <Types as HasScalarType>::Scalar {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Types)>>::Output,
        >>::Delegate as AreaCalculator<__Context__, Types>>::area(__context__)
    }
}
impl<
    __Context__,
    Types,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, (Types)>
for RedirectLookup<__Components__, __Path__>
where
    Types: HasScalarType,
    __Path__: ConcatPath<Path!(@Types)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Types)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Types)>>::Output,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, (Types)>
        + AreaCalculator<__Context__, Types>,
{}
pub struct NoScalar;
pub trait CheckMissingScalar: CanCalculateArea<NoScalar> {}
fn main() {}
