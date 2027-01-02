#![feature(prelude_import)]
//! An abstract type whose key is wired to a type, where a provider belongs.
//!
//! Each context is in a module of its own. Two have an entry for the plain key, one of them with
//! the short name in scope, and a `type` statement can stand in its place. The other two wire the
//! type behind a path and in a table of types, where the plain statement would not replace the
//! entry.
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
    pub trait HasUnitType {
        type Unit: Copy;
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
        type Unit: Copy;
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
    impl<__Components__> DefaultNamespace<__Components__> for UnitTypeProviderComponent {
        type Delegate = RedirectLookup<
            __Components__,
            Path!(@app.types.UnitTypeProviderComponent),
        >;
    }
    impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__>
    where
        __Type__: Copy,
    {
        type Unit = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
    for UseType<__Type__>
    where
        __Type__: Copy,
    {}
    impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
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
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub mod by_key {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProviderComponent;
    pub struct ByKey;
    impl DelegateComponent<ScalarTypeProviderComponent> for ByKey {
        type Delegate = f64;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for ByKey
    where
        f64: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
    {}
    trait __CanUseByKey<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseByKey<ScalarTypeProviderComponent, ()> for ByKey {}
}
pub mod by_short_name {
    use cgp::prelude::*;
    use crate::types::scalar_type_provider::Scalar;
    pub struct ByShortName;
    impl DelegateComponent<Scalar> for ByShortName {
        type Delegate = f32;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for ByShortName
    where
        f32: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    trait __CanUseByShortName<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseByShortName<Scalar, ()> for ByShortName {}
}
pub mod by_path {
    use cgp::prelude::*;
    use crate::types::UnitTypeProviderComponent;
    pub struct ByPath;
    impl<__Key__, __Value__> DelegateComponent<__Key__> for ByPath
    where
        __Key__: DefaultNamespace<ByPath, Delegate = __Value__>,
    {
        type Delegate = __Value__;
    }
    impl<
        __Key__,
        __Value__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<__Key__, __Context__, __Params__> for ByPath
    where
        __Key__: DefaultNamespace<ByPath, Delegate = __Value__>,
        __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
    {}
    impl<
        __Wildcard__,
    > DelegateComponent<
        PathCons<
            Symbol!("app"),
            PathCons<Symbol!("types"), PathCons<UnitTypeProviderComponent, __Wildcard__>>,
        >,
    > for ByPath {
        type Delegate = u8;
    }
    impl<
        __Wildcard__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<
        PathCons<
            Symbol!("app"),
            PathCons<Symbol!("types"), PathCons<UnitTypeProviderComponent, __Wildcard__>>,
        >,
        __Context__,
        __Params__,
    > for ByPath
    where
        u8: IsProviderFor<
            PathCons<
                Symbol!("app"),
                PathCons<
                    Symbol!("types"),
                    PathCons<UnitTypeProviderComponent, __Wildcard__>,
                >,
            >,
            __Context__,
            __Params__,
        >,
    {}
    trait __CheckByPath<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckByPath<UnitTypeProviderComponent, ()> for ByPath {}
}
pub mod in_table {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProviderComponent;
    pub struct InTable;
    ///Wiring table `Types`.
    pub struct Types;
    impl DelegateComponent<ScalarTypeProviderComponent> for Types {
        type Delegate = u16;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for Types
    where
        u16: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
    {}
    impl DelegateComponent<ScalarTypeProviderComponent> for InTable {
        type Delegate = Types;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for InTable
    where
        Types: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
    {}
    trait __CheckInTable<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckInTable<ScalarTypeProviderComponent, ()> for InTable {}
}
fn main() {}
