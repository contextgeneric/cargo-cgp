#![feature(prelude_import)]
//! An **abstract type** the context binds to one concrete type while a provider it uses pins the
//! same abstract type to another. `HasScalarType` is an [abstract-type
//! component](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/abstract-types.md):
//! generic code names `Scalar` without committing to a concrete type, and the context chooses one
//! by wiring `ScalarTypeProviderComponent` to `UseType<T>`. Here `Rectangle` wires it to
//! `UseType<u32>`, but `RectangleArea` pins it with the `#[use_type(HasScalarType.{Scalar = f64})]`
//! equality form, so the provider needs `Scalar = f64`.
//!
//! This is the abstract-type sibling of the `HasField` mismatch in
//! [`field_type_mismatch`](../field-types/field_type_mismatch.rs), and it fails the same way:
//! `Rectangle: HasScalarType` *is* implemented, so the trait bound holds and only the
//! associated-type projection `<Rectangle as HasScalarType>::Scalar == f64` fails: an `E0271`.
//!
//! The driver resolves it the same way too: the walk reaches the provider impl whose every
//! trait-clause dependency holds, finds the unmet projection it carries, normalizes
//! `<Rectangle as HasScalarType>::Scalar` to read the type the context actually supplies (`u32`),
//! and rewrites the main message into the `[CGP-E005]` abstract-type form over the dependency
//! chain. The trait is a `#[cgp_type]` component (recognized structurally, by its provider carrying
//! the `UseType` blanket), so the message says "abstract type". Where rustc's raw output aims
//! `expected this to be `f64`` at the `#[cgp_type]` attribute and never states the type the context
//! supplies at all, the reshaped message names both sides. The `E0271` Rust code is kept.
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
pub trait CanCalculateArea: HasScalarType {
    fn area(&self) -> <Self as HasScalarType>::Scalar;
}
impl<__Context__> CanCalculateArea for __Context__
where
    __Context__: HasScalarType,
    __Context__: AreaCalculator<__Context__>,
{
    fn area(&self) -> <Self as HasScalarType>::Scalar {
        <__Context__ as AreaCalculator<__Context__>>::area(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
>: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
where
    __Context__: HasScalarType,
{
    fn area(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Context__: HasScalarType,
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: HasScalarType,
    __Context__: CanCalculateArea,
{
    fn area(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
        <__Context__ as CanCalculateArea>::area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
where
    __Context__: HasScalarType,
    __Context__: CanCalculateArea,
{}
impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasScalarType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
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
    __Context__: HasScalarType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
    __Context__: HasScalarType<Scalar = f64>,
{
    fn area(__context__: &__Context__) -> f64 {
        let width: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("width"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        width * height
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
    __Context__: HasScalarType<Scalar = f64>,
{}
///Provider `RectangleArea` for [`AreaCalculator`].
pub struct RectangleArea;
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
impl HasField<Symbol!("width")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
impl HasField<Symbol!("height")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &Self::Value {
        &self.height
    }
}
impl HasFieldMut<Symbol!("height")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &mut Self::Value {
        &mut self.height
    }
}
impl DelegateComponent<ScalarTypeProviderComponent> for Rectangle {
    type Delegate = UseType<u32>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for Rectangle
where
    UseType<u32>: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
    type Delegate = RectangleArea;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Rectangle
where
    RectangleArea: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
trait __CheckRectangle<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRectangle<AreaCalculatorComponent, ()> for Rectangle {}
fn main() {}
