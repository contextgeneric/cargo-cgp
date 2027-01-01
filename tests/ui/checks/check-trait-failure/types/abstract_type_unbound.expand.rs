#![feature(prelude_import)]
//! Contexts that do not bind an abstract type, each in a module of its own.
//!
//! One type is missing at a call and one at a check, two types are missing together, and the error
//! type is missing beside the component that raises errors. One module has another `Scalar` in
//! scope, one has imported the short name already, and one type takes an argument.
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
    pub trait HasValueTypeAt<Tag> {
        type Value;
    }
    impl<__Context__, Tag> HasValueTypeAt<Tag> for __Context__
    where
        __Context__: ValueTypeAtProvider<__Context__, Tag>,
    {
        type Value = <__Context__ as ValueTypeAtProvider<__Context__, Tag>>::Value;
    }
    ///Provider trait for [`HasValueTypeAt`]. A provider imports this trait's component key, [`ValueTypeAtProviderComponent`], beside it.
    pub trait ValueTypeAtProvider<
        __Context__,
        Tag,
    >: IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)> {
        type Value;
    }
    impl<__Provider__, __Context__, Tag> ValueTypeAtProvider<__Context__, Tag>
    for __Provider__
    where
        __Provider__: DelegateComponent<ValueTypeAtProviderComponent<Tag>>
            + IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)>,
        <__Provider__ as DelegateComponent<
            ValueTypeAtProviderComponent<Tag>,
        >>::Delegate: ValueTypeAtProvider<__Context__, Tag>,
    {
        type Value = <<__Provider__ as DelegateComponent<
            ValueTypeAtProviderComponent<Tag>,
        >>::Delegate as ValueTypeAtProvider<__Context__, Tag>>::Value;
    }
    mod __has_value_type_at {
        ///Component marker for [`HasValueTypeAt`](super::HasValueTypeAt).
        pub struct ValueTypeAtProviderComponent<Tag>(
            pub ::core::marker::PhantomData<Tag>,
        );
        ///The short name of the key of [`HasValueTypeAt`](super::HasValueTypeAt), for a `type` statement.
        pub mod value_type_at_provider {
            ///The short name of [`ValueTypeAtProviderComponent`](super::ValueTypeAtProviderComponent), for a `type` statement.
            pub type Value<Tag> = super::ValueTypeAtProviderComponent<Tag>;
        }
    }
    pub use __has_value_type_at::ValueTypeAtProviderComponent;
    pub use __has_value_type_at::value_type_at_provider;
    impl<Tag> IsTypeComponent for value_type_at_provider::Value<Tag> {}
    impl<__Context__, Tag> ValueTypeAtProvider<__Context__, Tag> for UseContext
    where
        __Context__: HasValueTypeAt<Tag>,
    {
        type Value = <__Context__ as HasValueTypeAt<Tag>>::Value;
    }
    impl<
        __Context__,
        Tag,
    > IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)> for UseContext
    where
        __Context__: HasValueTypeAt<Tag>,
    {}
    impl<
        __Context__,
        Tag,
        __Components__,
        __Path__,
    > ValueTypeAtProvider<__Context__, Tag> for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Tag)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
        >>::Delegate: ValueTypeAtProvider<__Context__, Tag>,
    {
        type Value = <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
        >>::Delegate as ValueTypeAtProvider<__Context__, Tag>>::Value;
    }
    impl<
        __Context__,
        Tag,
        __Components__,
        __Path__,
    > IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Tag)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
        >>::Delegate: IsProviderFor<
                ValueTypeAtProviderComponent<Tag>,
                __Context__,
                (Tag),
            > + ValueTypeAtProvider<__Context__, Tag>,
    {}
    impl<__Type__, __Context__, Tag> ValueTypeAtProvider<__Context__, Tag>
    for UseType<__Type__> {
        type Value = __Type__;
    }
    impl<
        __Type__,
        __Context__,
        Tag,
    > IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__, Tag> ValueTypeAtProvider<__Context__, Tag>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ValueTypeAtProviderComponent<Tag>,
            Type = __Type__,
        >,
    {
        type Value = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
        Tag,
    > IsProviderFor<ValueTypeAtProviderComponent<Tag>, __Context__, (Tag)>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ValueTypeAtProviderComponent<Tag>,
            Type = __Type__,
        >,
    {}
    ///The trait for the `double` operation.
    pub trait Double: HasScalarType {
        ///The `double` operation.
        fn double(
            &self,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasScalarType>::Scalar);
    }
    impl<__Context__> Double for __Context__
    where
        CopyField: ValueGetter<
            Self,
            Symbol!("scalar"),
            Value = <Self as HasScalarType>::Scalar,
        >,
        Self: HasScalarType,
    {
        fn double(
            &self,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasScalarType>::Scalar) {
            let scalar: <Self as HasScalarType>::Scalar = <CopyField as ValueGetter<
                Self,
                Symbol!("scalar"),
            >>::get_value(self, ::core::marker::PhantomData);
            (scalar, scalar)
        }
    }
    ///The trait for the `measure` operation.
    pub trait Measure: HasScalarType + HasUnitType {
        ///The `measure` operation.
        fn measure(
            &self,
            scalar: <Self as HasScalarType>::Scalar,
            unit: <Self as HasUnitType>::Unit,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasUnitType>::Unit);
    }
    impl<__Context__> Measure for __Context__
    where
        Self: HasScalarType,
        Self: HasUnitType,
    {
        fn measure(
            &self,
            scalar: <Self as HasScalarType>::Scalar,
            unit: <Self as HasUnitType>::Unit,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasUnitType>::Unit) {
            (scalar, unit)
        }
    }
    pub trait CanLoad: HasErrorType {
        fn load(&self) -> Result<u8, <Self as HasErrorType>::Error>;
    }
    impl<__Context__> CanLoad for __Context__
    where
        __Context__: HasErrorType,
        __Context__: Loader<__Context__>,
    {
        fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
            <__Context__ as Loader<__Context__>>::load(self)
        }
    }
    ///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
    pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
    where
        __Context__: HasErrorType,
    {
        fn load(
            __context__: &__Context__,
        ) -> Result<u8, <__Context__ as HasErrorType>::Error>;
    }
    impl<__Provider__, __Context__> Loader<__Context__> for __Provider__
    where
        __Context__: HasErrorType,
        __Provider__: DelegateComponent<LoaderComponent>
            + IsProviderFor<LoaderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate: Loader<__Context__>,
    {
        fn load(
            __context__: &__Context__,
        ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
            <<__Provider__ as DelegateComponent<
                LoaderComponent,
            >>::Delegate as Loader<__Context__>>::load(__context__)
        }
    }
    ///Component marker for [`CanLoad`].
    pub struct LoaderComponent;
    impl<__Context__> Loader<__Context__> for UseContext
    where
        __Context__: HasErrorType,
        __Context__: CanLoad,
    {
        fn load(
            __context__: &__Context__,
        ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
            <__Context__ as CanLoad>::load(__context__)
        }
    }
    impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for UseContext
    where
        __Context__: HasErrorType,
        __Context__: CanLoad,
    {}
    impl<__Context__, __Components__, __Path__> Loader<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasErrorType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Loader<__Context__>,
    {
        fn load(
            __context__: &__Context__,
        ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Loader<__Context__>>::load(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<LoaderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasErrorType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<LoaderComponent, __Context__, ()>
            + Loader<__Context__>,
    {}
    impl<__Context__> Loader<__Context__> for LoadOrFail
    where
        __Context__: CanRaiseError<String>,
        __Context__: HasErrorType,
    {
        fn load(
            __context__: &__Context__,
        ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
            Err(__Context__::raise_error(String::new()))
        }
    }
    impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadOrFail
    where
        __Context__: CanRaiseError<String>,
        __Context__: HasErrorType,
    {}
    ///Provider `LoadOrFail` for [`Loader`].
    pub struct LoadOrFail;
}
/// One type, at a call.
pub mod called {
    use cgp::prelude::*;
    use crate::types::Double;
    pub struct Called {
        pub scalar: f64,
    }
    impl HasField<Symbol!("scalar")> for Called {
        type Value = f64;
        fn get_field(
            &self,
            key: ::core::marker::PhantomData<Symbol!("scalar")>,
        ) -> &Self::Value {
            &self.scalar
        }
    }
    impl HasFieldMut<Symbol!("scalar")> for Called {
        fn get_field_mut(
            &mut self,
            key: ::core::marker::PhantomData<Symbol!("scalar")>,
        ) -> &mut Self::Value {
            &mut self.scalar
        }
    }
    pub fn run(called: &Called) {
        called.double();
    }
}
/// One type, at a check.
pub mod checked {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProviderComponent;
    pub struct Checked;
    trait __CheckChecked<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckChecked<ScalarTypeProviderComponent, ()> for Checked {}
}
/// Two types at one call.
pub mod two_types {
    use crate::types::Measure;
    pub struct TwoTypes;
    pub fn run(two_types: &TwoTypes) {
        two_types.measure(1.0, 2);
    }
}
/// The error type, beside a component that is no type.
pub mod loading {
    use cgp::prelude::*;
    use crate::types::{LoadOrFail, LoaderComponent};
    pub struct Loading;
    impl DelegateComponent<LoaderComponent> for Loading {
        type Delegate = LoadOrFail;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<LoaderComponent, __Context__, __Params__> for Loading
    where
        LoadOrFail: IsProviderFor<LoaderComponent, __Context__, __Params__>,
    {}
    trait __CheckLoading<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckLoading<LoaderComponent, ()> for Loading {}
}
/// The module has another `Scalar`, so an import of the short name would conflict with it.
pub mod name_taken {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProviderComponent;
    pub struct Scalar(pub f64);
    pub struct NameTaken;
    trait __CheckNameTaken<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckNameTaken<ScalarTypeProviderComponent, ()> for NameTaken {}
}
/// The module has the short name already, for another context.
pub mod imported {
    use cgp::prelude::*;
    use crate::types::ScalarTypeProviderComponent;
    use crate::types::scalar_type_provider::Scalar as Number;
    pub struct Bound;
    pub struct Imported;
    impl DelegateComponent<Number> for Bound
    where
        TypeKey<Number>: ::core::marker::Sized,
    {
        type Delegate = UseType<f64>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Number, __Context__, __Params__>
    for Bound
    where
        UseType<f64>: IsProviderFor<Number, __Context__, __Params__>,
    {}
    trait __CheckImported<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckImported<ScalarTypeProviderComponent, ()> for Imported {}
}
/// The key of the type takes an argument.
pub mod with_argument {
    use cgp::prelude::*;
    use crate::types::ValueTypeAtProviderComponent;
    pub struct NameTag;
    pub struct WithArgument;
    trait __CheckWithArgument<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckWithArgument<ValueTypeAtProviderComponent<NameTag>, NameTag>
    for WithArgument {}
}
fn main() {}
