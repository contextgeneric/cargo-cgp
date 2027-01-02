#![feature(prelude_import)]
//! The import of an abstract type's key, which `#[cgp_type]` declares in a private module.
//!
//! The macro re-exports `ScalarTypeProviderComponent` beside the trait, so the fix for `App` and
//! for the header of `UseFloat` imports it from `types`, as it does for any other component, and
//! not through the module `__has_scalar_type`. One path leads to the key, so an editor can apply
//! the fix. `Local` is wired in the trait's own module, where the key needs no import.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod types {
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
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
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
    pub struct Local;
    impl DelegateComponent<ScalarTypeProviderComponent> for Local {
        type Delegate = UseType<f32>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for Local
    where
        UseType<
            f32,
        >: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
    {}
}
pub mod contexts {
    use cgp::prelude::*;
    pub struct App;
    impl DelegateComponent<ScalarTypeProviderComponent> for App {
        type Delegate = UseType<f64>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for App
    where
        UseType<
            f64,
        >: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
    {}
}
pub mod providers {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProvider;
    impl<__Context__> ScalarTypeProvider<__Context__> for UseFloat {
        type Scalar = f64;
    }
    impl<__Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
    for UseFloat {}
    ///Provider `UseFloat` for [`ScalarTypeProvider`].
    pub struct UseFloat;
}
fn main() {}
