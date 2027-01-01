#![feature(prelude_import)]
//! A misspelled `#[use_type]` import on a component and on a getter trait.
//!
//! The component's method uses the name twice, and rustc reports each place once, although
//! `#[cgp_component]` copies the method into two traits. The tool replaces the help of each report
//! with the rename in the import.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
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
pub trait CanScale: HasScalarType {
    fn scale(
        &self,
        value: <Self as HasScalarType>::Scalr,
    ) -> <Self as HasScalarType>::Scalr;
}
impl<__Context__> CanScale for __Context__
where
    __Context__: HasScalarType,
    __Context__: Scaler<__Context__>,
{
    fn scale(
        &self,
        value: <Self as HasScalarType>::Scalr,
    ) -> <Self as HasScalarType>::Scalr {
        <__Context__ as Scaler<__Context__>>::scale(self, value)
    }
}
///Provider trait for [`CanScale`]. A provider imports this trait's component key, [`ScalerComponent`], beside it.
pub trait Scaler<__Context__>: IsProviderFor<ScalerComponent, __Context__, ()>
where
    __Context__: HasScalarType,
{
    fn scale(
        __context__: &__Context__,
        value: <__Context__ as HasScalarType>::Scalr,
    ) -> <__Context__ as HasScalarType>::Scalr;
}
impl<__Provider__, __Context__> Scaler<__Context__> for __Provider__
where
    __Context__: HasScalarType,
    __Provider__: DelegateComponent<ScalerComponent>
        + IsProviderFor<ScalerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ScalerComponent>>::Delegate: Scaler<__Context__>,
{
    fn scale(
        __context__: &__Context__,
        value: <__Context__ as HasScalarType>::Scalr,
    ) -> <__Context__ as HasScalarType>::Scalr {
        <<__Provider__ as DelegateComponent<
            ScalerComponent,
        >>::Delegate as Scaler<__Context__>>::scale(__context__, value)
    }
}
///Component marker for [`CanScale`].
pub struct ScalerComponent;
impl<__Context__> Scaler<__Context__> for UseContext
where
    __Context__: HasScalarType,
    __Context__: CanScale,
{
    fn scale(
        __context__: &__Context__,
        value: <__Context__ as HasScalarType>::Scalr,
    ) -> <__Context__ as HasScalarType>::Scalr {
        <__Context__ as CanScale>::scale(__context__, value)
    }
}
impl<__Context__> IsProviderFor<ScalerComponent, __Context__, ()> for UseContext
where
    __Context__: HasScalarType,
    __Context__: CanScale,
{}
impl<__Context__, __Components__, __Path__> Scaler<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasScalarType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Scaler<__Context__>,
{
    fn scale(
        __context__: &__Context__,
        value: <__Context__ as HasScalarType>::Scalr,
    ) -> <__Context__ as HasScalarType>::Scalr {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Scaler<__Context__>>::scale(__context__, value)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ScalerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasScalarType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ScalerComponent, __Context__, ()> + Scaler<__Context__>,
{}
pub trait HasScale: HasScalarType {
    fn scale(&self) -> &<Self as HasScalarType>::Scalr;
}
impl<__Context__> HasScale for __Context__
where
    __Context__: HasScalarType,
    __Context__: HasField<
        Symbol!("scale"),
        Value = <__Context__ as HasScalarType>::Scalr,
    >,
{
    fn scale(&self) -> &<__Context__ as HasScalarType>::Scalr {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("scale")>)
    }
}
fn main() {}
