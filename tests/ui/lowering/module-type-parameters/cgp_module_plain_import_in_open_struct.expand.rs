#![feature(prelude_import)]
//! A `#[cgp_fn]` imports the module type `Label` plain and puts it into the open struct `Shape`,
//! whose field has the type. The plain import keeps `Label` opaque, so the hidden enum `__Label` is
//! expected here, and the associated type is found, the other way round than for a call. The
//! message must say that `Label` is not open in `shape_of`, and that the fix is `open Label` in the
//! import that is there. Today, rustc's `E0308` proposes a constraint on `__Label`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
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
///Component marker for [`HasNameType`].
pub struct NameTypeProviderComponent;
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
impl<Name, __Context__> NameTypeProvider<__Context__> for UseType<Name> {
    type Name = Name;
}
impl<Name, __Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseType<Name> {}
impl<__Provider__, Name, __Context__> NameTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = Name>,
{
    type Name = Name;
}
impl<
    __Provider__,
    Name,
    __Context__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = Name>,
{}
mod shape_types {
    use super::HasNameType;
    #[doc(hidden)]
    pub enum __Label<Name> {
        Named(Name),
        Blank,
    }
    pub type Label<Context> = __Label<<Context as HasNameType>::Name>;
    #[doc(hidden)]
    pub struct __Shape<Name> {
        pub label: __Label<Name>,
    }
    pub type Shape<Context> = __Shape<<Context as HasNameType>::Name>;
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
///The trait for the `shape_of` operation.
pub trait ShapeOf: HasShapeTypes {
    ///The `shape_of` operation.
    fn shape_of(
        &self,
        label: <Self as HasShapeTypes>::Label,
    ) -> <Self as HasShapeTypes>::Shape;
}
impl<__Context__> ShapeOf for __Context__
where
    Self: HasShapeTypes<Shape = Shape<Self>>,
{
    fn shape_of(
        &self,
        label: <Self as HasShapeTypes>::Label,
    ) -> <Self as HasShapeTypes>::Shape {
        Shape::<Self> { label }
    }
}
fn main() {}
