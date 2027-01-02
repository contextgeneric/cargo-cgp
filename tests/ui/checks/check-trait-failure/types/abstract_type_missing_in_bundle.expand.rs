#![feature(prelude_import)]
//! Contexts that delegate abstract types to a table of types, which does not bind them.
//!
//! One type is missing from the table of `App`, and two from that of `Measured`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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
pub trait HasUnitType {
    type Unit;
}
impl<__Context__> HasUnitType for __Context__
where
    __Context__: UnitTypeProvider<__Context__>,
{
    type Unit = <__Context__ as UnitTypeProvider<__Context__>>::Unit;
}
///Provider trait for [`HasUnitType`]. A provider imports this trait's component key, [`UnitTypeProviderComponent`], beside it.
pub trait UnitTypeProvider<
    __Context__,
>: IsProviderFor<UnitTypeProviderComponent, __Context__, ()> {
    type Unit;
}
impl<__Provider__, __Context__> UnitTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UnitTypeProviderComponent>
        + IsProviderFor<UnitTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
mod __has_unit_type {
    ///Component marker for [`HasUnitType`](super::HasUnitType).
    pub struct UnitTypeProviderComponent;
    ///The short name of the key of [`HasUnitType`](super::HasUnitType), for a `type` statement.
    pub mod unit_type_provider {
        ///The short name of [`UnitTypeProviderComponent`](super::UnitTypeProviderComponent), for a `type` statement.
        pub type Unit = super::UnitTypeProviderComponent;
    }
}
pub use __has_unit_type::UnitTypeProviderComponent;
pub use __has_unit_type::unit_type_provider;
impl IsTypeComponent for unit_type_provider::Unit {}
impl<__Context__> UnitTypeProvider<__Context__> for UseContext
where
    __Context__: HasUnitType,
{
    type Unit = <__Context__ as HasUnitType>::Unit;
}
impl<__Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasUnitType,
{}
impl<__Context__, __Components__, __Path__> UnitTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
        + UnitTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
    type Unit = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{
    type Unit = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{}
pub trait HasLabelType {
    type Label;
}
impl<__Context__> HasLabelType for __Context__
where
    __Context__: LabelTypeProvider<__Context__>,
{
    type Label = <__Context__ as LabelTypeProvider<__Context__>>::Label;
}
///Provider trait for [`HasLabelType`]. A provider imports this trait's component key, [`LabelTypeProviderComponent`], beside it.
pub trait LabelTypeProvider<
    __Context__,
>: IsProviderFor<LabelTypeProviderComponent, __Context__, ()> {
    type Label;
}
impl<__Provider__, __Context__> LabelTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LabelTypeProviderComponent>
        + IsProviderFor<LabelTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate: LabelTypeProvider<__Context__>,
{
    type Label = <<__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate as LabelTypeProvider<__Context__>>::Label;
}
mod __has_label_type {
    ///Component marker for [`HasLabelType`](super::HasLabelType).
    pub struct LabelTypeProviderComponent;
    ///The short name of the key of [`HasLabelType`](super::HasLabelType), for a `type` statement.
    pub mod label_type_provider {
        ///The short name of [`LabelTypeProviderComponent`](super::LabelTypeProviderComponent), for a `type` statement.
        pub type Label = super::LabelTypeProviderComponent;
    }
}
pub use __has_label_type::LabelTypeProviderComponent;
pub use __has_label_type::label_type_provider;
impl IsTypeComponent for label_type_provider::Label {}
impl<__Context__> LabelTypeProvider<__Context__> for UseContext
where
    __Context__: HasLabelType,
{
    type Label = <__Context__ as HasLabelType>::Label;
}
impl<__Context__> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasLabelType,
{}
impl<__Context__, __Components__, __Path__> LabelTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: LabelTypeProvider<__Context__>,
{
    type Label = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as LabelTypeProvider<__Context__>>::Label;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
        + LabelTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> LabelTypeProvider<__Context__> for UseType<__Type__> {
    type Label = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> LabelTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{
    type Label = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{}
///Wiring table `Types`.
pub struct Types;
impl DelegateComponent<LabelTypeProviderComponent> for Types {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__> for Types
where
    UseType<String>: IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__>,
{}
///Wiring table `OtherTypes`.
pub struct OtherTypes;
impl DelegateComponent<LabelTypeProviderComponent> for OtherTypes {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__> for OtherTypes
where
    UseType<String>: IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__>,
{}
pub struct App;
impl DelegateComponent<ScalarTypeProviderComponent> for App {
    type Delegate = Types;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for App
where
    Types: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ScalarTypeProviderComponent, ()> for App {}
///The trait for the `measure` operation.
pub trait Measure: HasScalarType + HasUnitType {
    ///The `measure` operation.
    fn measure(
        &self,
        scalar: <Self as HasScalarType>::Scalar,
        unit: <Self as HasUnitType>::Unit,
    ) -> (<Self as HasScalarType>::Scalar, <Self as HasUnitType>::Unit);
}
impl<__Context__> Measure for __Context__
where
    Self: HasScalarType,
    Self: HasUnitType,
{
    fn measure(
        &self,
        scalar: <Self as HasScalarType>::Scalar,
        unit: <Self as HasUnitType>::Unit,
    ) -> (<Self as HasScalarType>::Scalar, <Self as HasUnitType>::Unit) {
        (scalar, unit)
    }
}
pub struct Measured;
impl DelegateComponent<ScalarTypeProviderComponent> for Measured {
    type Delegate = OtherTypes;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for Measured
where
    OtherTypes: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<UnitTypeProviderComponent> for Measured {
    type Delegate = OtherTypes;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<UnitTypeProviderComponent, __Context__, __Params__> for Measured
where
    OtherTypes: IsProviderFor<UnitTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {
    Measured.measure(1.0, 2);
}
