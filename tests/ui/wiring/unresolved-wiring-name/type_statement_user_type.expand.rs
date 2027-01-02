#![feature(prelude_import)]
//! A type of the program in a `type` statement, where the key of an abstract type belongs.
//!
//! The structs `Color`, `Unit`, and `Scalar` are called like abstract types of the program. One
//! key is called `Color`, and two are called `Unit`. The key of `HasScalarType` is in the module
//! `provide_scalar`, after the name that the attribute gives the provider trait, and the tool does
//! not search for such a module.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod types {
    use cgp::prelude::*;
    pub trait HasColorType {
        type Color;
    }
    impl<__Context__> HasColorType for __Context__
    where
        __Context__: ColorTypeProvider<__Context__>,
    {
        type Color = <__Context__ as ColorTypeProvider<__Context__>>::Color;
    }
    ///Provider trait for [`HasColorType`]. A provider imports this trait's component key, [`ColorTypeProviderComponent`], beside it.
    pub trait ColorTypeProvider<
        __Context__,
    >: IsProviderFor<ColorTypeProviderComponent, __Context__, ()> {
        type Color;
    }
    impl<__Provider__, __Context__> ColorTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ColorTypeProviderComponent>
            + IsProviderFor<ColorTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ColorTypeProviderComponent,
        >>::Delegate: ColorTypeProvider<__Context__>,
    {
        type Color = <<__Provider__ as DelegateComponent<
            ColorTypeProviderComponent,
        >>::Delegate as ColorTypeProvider<__Context__>>::Color;
    }
    mod __has_color_type {
        ///Component marker for [`HasColorType`](super::HasColorType).
        pub struct ColorTypeProviderComponent;
        ///The short name of the key of [`HasColorType`](super::HasColorType), for a `type` statement.
        pub mod color_type_provider {
            ///The short name of [`ColorTypeProviderComponent`](super::ColorTypeProviderComponent), for a `type` statement.
            pub type Color = super::ColorTypeProviderComponent;
        }
    }
    pub use __has_color_type::ColorTypeProviderComponent;
    pub use __has_color_type::color_type_provider;
    impl IsTypeComponent for color_type_provider::Color {}
    impl<__Context__> ColorTypeProvider<__Context__> for UseContext
    where
        __Context__: HasColorType,
    {
        type Color = <__Context__ as HasColorType>::Color;
    }
    impl<__Context__> IsProviderFor<ColorTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasColorType,
    {}
    impl<__Context__, __Components__, __Path__> ColorTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ColorTypeProvider<__Context__>,
    {
        type Color = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ColorTypeProvider<__Context__>>::Color;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ColorTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ColorTypeProviderComponent, __Context__, ()>
            + ColorTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> ColorTypeProvider<__Context__> for UseType<__Type__> {
        type Color = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<ColorTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> ColorTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ColorTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Color = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<ColorTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ColorTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait HasScalarType {
        type Scalar;
    }
    impl<__Context__> HasScalarType for __Context__
    where
        __Context__: ProvideScalar<__Context__>,
    {
        type Scalar = <__Context__ as ProvideScalar<__Context__>>::Scalar;
    }
    ///Provider trait for [`HasScalarType`]. A provider imports this trait's component key, [`ProvideScalarComponent`], beside it.
    pub trait ProvideScalar<
        __Context__,
    >: IsProviderFor<ProvideScalarComponent, __Context__, ()> {
        type Scalar;
    }
    impl<__Provider__, __Context__> ProvideScalar<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ProvideScalarComponent>
            + IsProviderFor<ProvideScalarComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ProvideScalarComponent,
        >>::Delegate: ProvideScalar<__Context__>,
    {
        type Scalar = <<__Provider__ as DelegateComponent<
            ProvideScalarComponent,
        >>::Delegate as ProvideScalar<__Context__>>::Scalar;
    }
    mod __has_scalar_type {
        ///Component marker for [`HasScalarType`](super::HasScalarType).
        pub struct ProvideScalarComponent;
        ///The short name of the key of [`HasScalarType`](super::HasScalarType), for a `type` statement.
        pub mod provide_scalar {
            ///The short name of [`ProvideScalarComponent`](super::ProvideScalarComponent), for a `type` statement.
            pub type Scalar = super::ProvideScalarComponent;
        }
    }
    pub use __has_scalar_type::ProvideScalarComponent;
    pub use __has_scalar_type::provide_scalar;
    impl IsTypeComponent for provide_scalar::Scalar {}
    impl<__Context__> ProvideScalar<__Context__> for UseContext
    where
        __Context__: HasScalarType,
    {
        type Scalar = <__Context__ as HasScalarType>::Scalar;
    }
    impl<__Context__> IsProviderFor<ProvideScalarComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasScalarType,
    {}
    impl<__Context__, __Components__, __Path__> ProvideScalar<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ProvideScalar<__Context__>,
    {
        type Scalar = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ProvideScalar<__Context__>>::Scalar;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ProvideScalarComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ProvideScalarComponent, __Context__, ()>
            + ProvideScalar<__Context__>,
    {}
    impl<__Type__, __Context__> ProvideScalar<__Context__> for UseType<__Type__> {
        type Scalar = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<ProvideScalarComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> ProvideScalar<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<__Context__, ProvideScalarComponent, Type = __Type__>,
    {
        type Scalar = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<ProvideScalarComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<__Context__, ProvideScalarComponent, Type = __Type__>,
    {}
    pub mod lengths {
        use cgp::prelude::*;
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
        impl<
            __Type__,
            __Context__,
        > IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
        for UseType<__Type__> {}
        impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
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
            __Provider__: TypeProvider<
                __Context__,
                UnitTypeProviderComponent,
                Type = __Type__,
            >,
        {}
    }
    pub mod prices {
        use cgp::prelude::*;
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
        impl<
            __Type__,
            __Context__,
        > IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
        for UseType<__Type__> {}
        impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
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
            __Provider__: TypeProvider<
                __Context__,
                UnitTypeProviderComponent,
                Type = __Type__,
            >,
        {}
    }
}
pub struct Color;
pub struct Scalar;
pub struct Unit;
pub struct App;
impl DelegateComponent<Color> for App
where
    TypeKey<Color>: ::core::marker::Sized,
{
    type Delegate = UseType<u8>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Color, __Context__, __Params__>
for App
where
    UseType<u8>: IsProviderFor<Color, __Context__, __Params__>,
{}
impl DelegateComponent<Scalar> for App
where
    TypeKey<Scalar>: ::core::marker::Sized,
{
    type Delegate = UseType<f64>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
for App
where
    UseType<f64>: IsProviderFor<Scalar, __Context__, __Params__>,
{}
impl DelegateComponent<Unit> for App
where
    TypeKey<Unit>: ::core::marker::Sized,
{
    type Delegate = UseType<u16>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Unit, __Context__, __Params__>
for App
where
    UseType<u16>: IsProviderFor<Unit, __Context__, __Params__>,
{}
fn main() {}
