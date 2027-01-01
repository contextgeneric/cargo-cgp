#![feature(prelude_import)]
//! A `#[cgp_impl]` provider opens the module type `Shape` and passes on two of its fields, a
//! `Label` and a `Color` of the same module, without opening either type. Each call gives a
//! `[CGP-E073]` of its own, which must name `Label` in one and `Color` in the other, each with the
//! `help` that opens it.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasNameType {
    type Name;
}
impl<__Context__> HasNameType for __Context__
where
    __Context__: NameTypeProvider<__Context__>,
{
    type Name = <__Context__ as NameTypeProvider<__Context__>>::Name;
}
///Provider trait for [`HasNameType`]. A provider imports this trait's component key, [`NameTypeProviderComponent`], beside it.
pub trait NameTypeProvider<
    __Context__,
>: IsProviderFor<NameTypeProviderComponent, __Context__, ()> {
    type Name;
}
impl<__Provider__, __Context__> NameTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NameTypeProviderComponent>
        + IsProviderFor<NameTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
mod __has_name_type {
    ///Component marker for [`HasNameType`](super::HasNameType).
    pub struct NameTypeProviderComponent;
    ///The short name of the key of [`HasNameType`](super::HasNameType), for a `type` statement.
    pub mod name_type_provider {
        ///The short name of [`NameTypeProviderComponent`](super::NameTypeProviderComponent), for a `type` statement.
        pub type Name = super::NameTypeProviderComponent;
    }
}
pub use __has_name_type::NameTypeProviderComponent;
pub use __has_name_type::name_type_provider;
impl IsTypeComponent for name_type_provider::Name {}
impl<__Context__> NameTypeProvider<__Context__> for UseContext
where
    __Context__: HasNameType,
{
    type Name = <__Context__ as HasNameType>::Name;
}
impl<__Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasNameType,
{}
impl<__Context__, __Components__, __Path__> NameTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NameTypeProviderComponent, __Context__, ()>
        + NameTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> NameTypeProvider<__Context__> for UseType<__Type__> {
    type Name = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> NameTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{
    type Name = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{}
mod shape_types {
    use super::HasNameType;
    #[doc(hidden)]
    pub mod shape_types_types {
        #[allow(unused_imports)]
        use super::*;
        pub enum Label<Name> {
            Named(Name),
            Blank,
        }
        pub struct Color<Name> {
            pub name: Name,
        }
        pub struct Shape<Name> {
            pub label: shape_types_types::Label<Name>,
            pub color: shape_types_types::Color<Name>,
        }
    }
    pub type Label<Context> = shape_types_types::Label<<Context as HasNameType>::Name>;
    pub type Color<Context> = shape_types_types::Color<<Context as HasNameType>::Name>;
    pub type Shape<Context> = shape_types_types::Shape<<Context as HasNameType>::Name>;
    ///The trait for the `shape_types` module.
    pub trait HasShapeTypes: HasNameType {
        ///The `Label` type.
        type Label;
        ///The `Color` type.
        type Color;
        ///The `Shape` type.
        type Shape;
    }
    impl<__Context__> HasShapeTypes for __Context__
    where
        Self: HasNameType,
    {
        ///The `Label` type.
        type Label = Label<Self>;
        ///The `Color` type.
        type Color = Color<Self>;
        ///The `Shape` type.
        type Shape = Shape<Self>;
    }
}
pub use shape_types::*;
///The trait for the `is_blank` operation.
pub trait IsBlank: HasShapeTypes {
    ///The `is_blank` operation.
    fn is_blank(&self, label: <Self as HasShapeTypes>::Label) -> bool;
}
impl<__Context__> IsBlank for __Context__
where
    Self: HasShapeTypes<Label = Label<Self>>,
{
    fn is_blank(&self, label: <Self as HasShapeTypes>::Label) -> bool {
        match label {
            Label::<Self>::Blank => true,
            Label::<Self>::Named(_) => false,
        }
    }
}
///The trait for the `color_name` operation.
pub trait ColorName: HasShapeTypes + HasNameType {
    ///The `color_name` operation.
    fn color_name(
        &self,
        color: <Self as HasShapeTypes>::Color,
    ) -> <Self as HasNameType>::Name;
}
impl<__Context__> ColorName for __Context__
where
    Self: HasShapeTypes<Color = Color<Self>>,
    Self: HasNameType,
{
    fn color_name(
        &self,
        color: <Self as HasShapeTypes>::Color,
    ) -> <Self as HasNameType>::Name {
        color.name
    }
}
pub trait CanDescribeShape: HasShapeTypes + HasNameType {
    fn describe_shape(
        &self,
        shape: <Self as HasShapeTypes>::Shape,
    ) -> (bool, <Self as HasNameType>::Name);
}
impl<__Context__> CanDescribeShape for __Context__
where
    __Context__: HasShapeTypes + HasNameType,
    __Context__: ShapeDescriber<__Context__>,
{
    fn describe_shape(
        &self,
        shape: <Self as HasShapeTypes>::Shape,
    ) -> (bool, <Self as HasNameType>::Name) {
        <__Context__ as ShapeDescriber<__Context__>>::describe_shape(self, shape)
    }
}
///Provider trait for [`CanDescribeShape`]. A provider imports this trait's component key, [`ShapeDescriberComponent`], beside it.
pub trait ShapeDescriber<
    __Context__,
>: IsProviderFor<ShapeDescriberComponent, __Context__, ()>
where
    __Context__: HasShapeTypes + HasNameType,
{
    fn describe_shape(
        __context__: &__Context__,
        shape: <__Context__ as HasShapeTypes>::Shape,
    ) -> (bool, <__Context__ as HasNameType>::Name);
}
impl<__Provider__, __Context__> ShapeDescriber<__Context__> for __Provider__
where
    __Context__: HasShapeTypes + HasNameType,
    __Provider__: DelegateComponent<ShapeDescriberComponent>
        + IsProviderFor<ShapeDescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ShapeDescriberComponent,
    >>::Delegate: ShapeDescriber<__Context__>,
{
    fn describe_shape(
        __context__: &__Context__,
        shape: <__Context__ as HasShapeTypes>::Shape,
    ) -> (bool, <__Context__ as HasNameType>::Name) {
        <<__Provider__ as DelegateComponent<
            ShapeDescriberComponent,
        >>::Delegate as ShapeDescriber<__Context__>>::describe_shape(__context__, shape)
    }
}
///Component marker for [`CanDescribeShape`].
pub struct ShapeDescriberComponent;
impl<__Context__> ShapeDescriber<__Context__> for UseContext
where
    __Context__: HasShapeTypes + HasNameType,
    __Context__: CanDescribeShape,
{
    fn describe_shape(
        __context__: &__Context__,
        shape: <__Context__ as HasShapeTypes>::Shape,
    ) -> (bool, <__Context__ as HasNameType>::Name) {
        <__Context__ as CanDescribeShape>::describe_shape(__context__, shape)
    }
}
impl<__Context__> IsProviderFor<ShapeDescriberComponent, __Context__, ()> for UseContext
where
    __Context__: HasShapeTypes + HasNameType,
    __Context__: CanDescribeShape,
{}
impl<__Context__, __Components__, __Path__> ShapeDescriber<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasShapeTypes + HasNameType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: ShapeDescriber<__Context__>,
{
    fn describe_shape(
        __context__: &__Context__,
        shape: <__Context__ as HasShapeTypes>::Shape,
    ) -> (bool, <__Context__ as HasNameType>::Name) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ShapeDescriber<__Context__>>::describe_shape(__context__, shape)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ShapeDescriberComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasShapeTypes + HasNameType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ShapeDescriberComponent, __Context__, ()>
        + ShapeDescriber<__Context__>,
{}
impl<__Context__> ShapeDescriber<__Context__> for DescribeByParts
where
    __Context__: IsBlank + ColorName,
    __Context__: HasShapeTypes<Shape = Shape<__Context__>>,
    __Context__: HasNameType,
{
    fn describe_shape(
        __context__: &__Context__,
        shape: <__Context__ as HasShapeTypes>::Shape,
    ) -> (bool, <__Context__ as HasNameType>::Name) {
        let blank = __context__.is_blank(shape.label);
        let name = __context__.color_name(shape.color);
        (blank, name)
    }
}
impl<__Context__> IsProviderFor<ShapeDescriberComponent, __Context__, ()>
for DescribeByParts
where
    __Context__: IsBlank + ColorName,
    __Context__: HasShapeTypes<Shape = Shape<__Context__>>,
    __Context__: HasNameType,
{}
///Provider `DescribeByParts` for [`ShapeDescriber`].
pub struct DescribeByParts;
fn main() {}
