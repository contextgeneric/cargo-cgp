#![feature(prelude_import)]
//! An abstract type that is bound to its own key.
//!
//! The module imports the short name of the key and declares no `Scalar` of its own, so both sides
//! of the statement name the key.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod types {
    use cgp::prelude::*;
    pub trait HasScalarType {
        type Scalar: Copy;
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
        type Scalar: Copy;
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
    impl<__Type__, __Context__> ScalarTypeProvider<__Context__> for UseType<__Type__>
    where
        __Type__: Copy,
    {
        type Scalar = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()> for UseType<__Type__>
    where
        __Type__: Copy,
    {}
    impl<__Provider__, __Type__, __Context__> ScalarTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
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
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            ScalarTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
use cgp::prelude::*;
use crate::types::scalar_type_provider::Scalar;
pub struct App;
impl DelegateComponent<Scalar> for App
where
    TypeKey<Scalar>: ::core::marker::Sized,
{
    type Delegate = UseType<Scalar>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
for App
where
    UseType<Scalar>: IsProviderFor<Scalar, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseApp<Scalar, ()> for App {}
fn main() {}
