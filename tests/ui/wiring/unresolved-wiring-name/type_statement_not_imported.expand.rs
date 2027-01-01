#![feature(prelude_import)]
//! `type` statements whose name resolves to nothing: a short name that is not imported, and one
//! that is misspelled.
//!
//! Each context is in a module of its own. Three lack an import: of a type of this crate, of
//! `Error` from `cgp`, and of a name in a path. Three misspell a name: one that is in scope, one
//! that is not, and one beside the right statement, where an edit would bind the type twice. The
//! last one names a short name that two abstract types have, so rustc's error stays, which lists
//! both.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod shop {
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
    impl<__Components__> DefaultNamespace<__Components__> for UnitTypeProviderComponent {
        type Delegate = RedirectLookup<
            __Components__,
            Path!(@shop.types.UnitTypeProviderComponent),
        >;
    }
    impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
        type Unit = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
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
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> LabelTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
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
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub mod mall {
    use cgp::prelude::*;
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
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> LabelTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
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
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
/// A struct with the name of the abstract type, which a statement cannot bind.
pub mod units {
    pub struct Scalar;
}
pub mod not_imported {
    use cgp::prelude::*;
    pub struct App;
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
}
pub mod error_not_imported {
    use cgp::prelude::*;
    pub struct App;
    impl DelegateComponent<Error> for App
    where
        TypeKey<Error>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
    for App
    where
        UseType<String>: IsProviderFor<Error, __Context__, __Params__>,
    {}
}
pub mod not_imported_in_path {
    use cgp::prelude::*;
    pub struct App;
    impl<__Key__, __Value__> DelegateComponent<__Key__> for App
    where
        __Key__: DefaultNamespace<App, Delegate = __Value__>,
    {
        type Delegate = __Value__;
    }
    impl<
        __Key__,
        __Value__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<__Key__, __Context__, __Params__> for App
    where
        __Key__: DefaultNamespace<App, Delegate = __Value__>,
        __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
    {}
    impl<
        __Wildcard__,
    > DelegateComponent<
        PathCons<
            Symbol!("shop"),
            PathCons<Symbol!("types"), PathCons<Unit, __Wildcard__>>,
        >,
    > for App
    where
        TypeKey<Unit>: ::core::marker::Sized,
    {
        type Delegate = UseType<u8>;
    }
    impl<
        __Wildcard__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<
        PathCons<
            Symbol!("shop"),
            PathCons<Symbol!("types"), PathCons<Unit, __Wildcard__>>,
        >,
        __Context__,
        __Params__,
    > for App
    where
        UseType<
            u8,
        >: IsProviderFor<
            PathCons<
                Symbol!("shop"),
                PathCons<Symbol!("types"), PathCons<Unit, __Wildcard__>>,
            >,
            __Context__,
            __Params__,
        >,
    {}
}
pub mod misspelled {
    use cgp::prelude::*;
    #[allow(unused_imports)]
    use crate::shop::scalar_type_provider::Scalar;
    pub struct App;
    impl DelegateComponent<Scaler> for App
    where
        TypeKey<Scaler>: ::core::marker::Sized,
    {
        type Delegate = UseType<f64>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scaler, __Context__, __Params__>
    for App
    where
        UseType<f64>: IsProviderFor<Scaler, __Context__, __Params__>,
    {}
}
pub mod misspelled_and_not_imported {
    use cgp::prelude::*;
    pub struct App;
    impl DelegateComponent<Scaler> for App
    where
        TypeKey<Scaler>: ::core::marker::Sized,
    {
        type Delegate = UseType<f64>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scaler, __Context__, __Params__>
    for App
    where
        UseType<f64>: IsProviderFor<Scaler, __Context__, __Params__>,
    {}
}
pub mod misspelled_beside_right_one {
    use cgp::prelude::*;
    use crate::shop::scalar_type_provider::Scalar;
    pub struct App;
    impl DelegateComponent<Scalar> for App
    where
        TypeKey<Scalar>: ::core::marker::Sized,
    {
        type Delegate = UseType<f32>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for App
    where
        UseType<f32>: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    impl DelegateComponent<Scaler> for App
    where
        TypeKey<Scaler>: ::core::marker::Sized,
    {
        type Delegate = UseType<f64>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scaler, __Context__, __Params__>
    for App
    where
        UseType<f64>: IsProviderFor<Scaler, __Context__, __Params__>,
    {}
}
pub mod two_of_one_name {
    use cgp::prelude::*;
    pub struct App;
    impl DelegateComponent<Label> for App
    where
        TypeKey<Label>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
    for App
    where
        UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
    {}
}
fn main() {}
