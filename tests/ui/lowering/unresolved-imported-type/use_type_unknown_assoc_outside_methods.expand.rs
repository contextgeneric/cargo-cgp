#![feature(prelude_import)]
//! A misspelled `#[use_type]` import whose type is used in a provider's associated type and in a
//! method.
//!
//! Both uses get the `help` that renames the import, in place of rustc's, which respells the use
//! alone.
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
pub trait CanMake {
    type Output;
    fn make(&self) -> Option<Self::Output>;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: Maker<__Context__>,
{
    type Output = <__Context__ as Maker<__Context__>>::Output;
    fn make(&self) -> Option<Self::Output> {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()> {
    type Output;
    fn make(__context__: &__Context__) -> Option<Self::Output>;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__: CanMake,
{
    type Output = <__Context__ as CanMake>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
impl<__Context__> Maker<__Context__> for MakeScalar
where
    __Context__: HasScalarType,
{
    type Output = <__Context__ as HasScalarType>::Scalr;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        let value: Option<<__Context__ as HasScalarType>::Scalr> = None;
        value
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeScalar
where
    __Context__: HasScalarType,
{}
///Provider `MakeScalar` for [`Maker`].
pub struct MakeScalar;
fn main() {}
