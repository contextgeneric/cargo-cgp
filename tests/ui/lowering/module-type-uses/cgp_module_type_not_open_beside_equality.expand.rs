#![feature(prelude_import)]
//! A `#[cgp_fn]` fixes the abstract type `Name` to `String` and does not open the module type
//! `Label`. The enum behind it reads `Label<String>` then, which names no context, and the same
//! text comes from a value of another context. The tool cannot tell the two apart, so rustc's
//! `E0308` stays, with its constraint on that enum. The fix is
//! `HasShapeTypes.{open Shape, open Label}`.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
        pub struct Shape<Name> {
            pub label: shape_types_types::Label<Name>,
        }
    }
    pub type Label<Context> = shape_types_types::Label<<Context as HasNameType>::Name>;
    pub type Shape<Context> = shape_types_types::Shape<<Context as HasNameType>::Name>;
    ///The trait for the `shape_types` module.
    pub trait HasShapeTypes: HasNameType {
        ///The `Label` type.
        type Label;
        ///The `Shape` type.
        type Shape;
    }
    impl<__Context__> HasShapeTypes for __Context__
    where
        Self: HasNameType,
    {
        ///The `Label` type.
        type Label = Label<Self>;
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
///The trait for the `is_blank_shape` operation.
pub trait IsBlankShape: HasNameType + HasShapeTypes {
    ///The `is_blank_shape` operation.
    fn is_blank_shape(&self, shape: <Self as HasShapeTypes>::Shape) -> bool;
}
impl<__Context__> IsBlankShape for __Context__
where
    Self: IsBlank,
    Self: HasNameType<Name = String>,
    Self: HasShapeTypes<Shape = Shape<Self>>,
{
    fn is_blank_shape(&self, shape: <Self as HasShapeTypes>::Shape) -> bool {
        self.is_blank(shape.label)
    }
}
fn main() {}
