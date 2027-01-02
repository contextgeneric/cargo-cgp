#![feature(prelude_import)]
//! A *nested* foreign `#[use_type(HasTypes.Types, HasScalarType.Scalar in Types)]`
//! import adds the two-hop bound `<Self as HasTypes>::Types: HasScalarType` to the
//! generated trait, so a context whose `Types` associated type does not implement
//! `HasScalarType` is rejected, which shows the transitively grounded foreign bound is
//! enforced at depth, not just for a directly named parameter.
//!
//! CGP emits the grounded bound and defers the check to `rustc`, which reports the missing
//! `NoScalar: HasScalarType` at the site that requires `App: GetScalar`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md and
//! cgp-knowledge-base/cgp/errors/checks/check-trait-failure.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasTypes {
    type Types;
}
impl<__Context__> HasTypes for __Context__
where
    __Context__: TypesTypeProvider<__Context__>,
{
    type Types = <__Context__ as TypesTypeProvider<__Context__>>::Types;
}
///Provider trait for [`HasTypes`]. A provider imports this trait's component key, [`TypesTypeProviderComponent`], beside it.
pub trait TypesTypeProvider<
    __Context__,
>: IsProviderFor<TypesTypeProviderComponent, __Context__, ()> {
    type Types;
}
impl<__Provider__, __Context__> TypesTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<TypesTypeProviderComponent>
        + IsProviderFor<TypesTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TypesTypeProviderComponent,
    >>::Delegate: TypesTypeProvider<__Context__>,
{
    type Types = <<__Provider__ as DelegateComponent<
        TypesTypeProviderComponent,
    >>::Delegate as TypesTypeProvider<__Context__>>::Types;
}
mod __has_types {
    ///Component marker for [`HasTypes`](super::HasTypes).
    pub struct TypesTypeProviderComponent;
    ///The short name of the key of [`HasTypes`](super::HasTypes), for a `type` statement.
    pub mod types_type_provider {
        ///The short name of [`TypesTypeProviderComponent`](super::TypesTypeProviderComponent), for a `type` statement.
        pub type Types = super::TypesTypeProviderComponent;
    }
}
pub use __has_types::TypesTypeProviderComponent;
pub use __has_types::types_type_provider;
impl IsTypeComponent for types_type_provider::Types {}
impl<__Context__> TypesTypeProvider<__Context__> for UseContext
where
    __Context__: HasTypes,
{
    type Types = <__Context__ as HasTypes>::Types;
}
impl<__Context__> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasTypes,
{}
impl<__Context__, __Components__, __Path__> TypesTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: TypesTypeProvider<__Context__>,
{
    type Types = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as TypesTypeProvider<__Context__>>::Types;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
        + TypesTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> TypesTypeProvider<__Context__> for UseType<__Type__> {
    type Types = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> TypesTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, TypesTypeProviderComponent, Type = __Type__>,
{
    type Types = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, TypesTypeProviderComponent, Type = __Type__>,
{}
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
///The trait for the `get_scalar` operation.
pub trait GetScalar: HasTypes
where
    <Self as HasTypes>::Types: HasScalarType,
{
    ///The `get_scalar` operation.
    fn get_scalar(&self) -> <<Self as HasTypes>::Types as HasScalarType>::Scalar;
}
impl<__Context__> GetScalar for __Context__
where
    Self: HasTypes,
    <Self as HasTypes>::Types: HasScalarType,
{
    fn get_scalar(&self) -> <<Self as HasTypes>::Types as HasScalarType>::Scalar {
        ::core::panicking::todo_default_msg()
    }
}
pub struct NoScalar;
pub struct App;
impl HasTypes for App {
    type Types = NoScalar;
}
fn assert_app()
where
    App: GetScalar,
{}
fn main() {}
