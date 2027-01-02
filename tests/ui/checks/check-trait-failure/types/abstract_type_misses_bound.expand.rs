#![feature(prelude_import)]
//! Abstract types that are bound to a type without the bound that their trait asks for.
//!
//! Each context is in a module of its own: one is checked and one is called, one error type lacks
//! `Debug`, one bound takes an argument, one statement has `UseType<..>` on its right side, and one
//! context lacks a field too.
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
    pub trait HasQuantityType: HasScalarType {
        type Quantity: From<<Self as HasScalarType>::Scalar>;
    }
    impl<__Context__> HasQuantityType for __Context__
    where
        __Context__: HasScalarType,
        __Context__: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <__Context__ as QuantityTypeProvider<__Context__>>::Quantity;
    }
    ///Provider trait for [`HasQuantityType`]. A provider imports this trait's component key, [`QuantityTypeProviderComponent`], beside it.
    pub trait QuantityTypeProvider<
        __Context__,
    >: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    where
        __Context__: HasScalarType,
    {
        type Quantity: From<<__Context__ as HasScalarType>::Scalar>;
    }
    impl<__Provider__, __Context__> QuantityTypeProvider<__Context__> for __Provider__
    where
        __Context__: HasScalarType,
        __Provider__: DelegateComponent<QuantityTypeProviderComponent>
            + IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            QuantityTypeProviderComponent,
        >>::Delegate: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <<__Provider__ as DelegateComponent<
            QuantityTypeProviderComponent,
        >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
    }
    mod __has_quantity_type {
        ///Component marker for [`HasQuantityType`](super::HasQuantityType).
        pub struct QuantityTypeProviderComponent;
        ///The short name of the key of [`HasQuantityType`](super::HasQuantityType), for a `type` statement.
        pub mod quantity_type_provider {
            ///The short name of [`QuantityTypeProviderComponent`](super::QuantityTypeProviderComponent), for a `type` statement.
            pub type Quantity = super::QuantityTypeProviderComponent;
        }
    }
    pub use __has_quantity_type::QuantityTypeProviderComponent;
    pub use __has_quantity_type::quantity_type_provider;
    impl IsTypeComponent for quantity_type_provider::Quantity {}
    impl<__Context__> QuantityTypeProvider<__Context__> for UseContext
    where
        __Context__: HasScalarType,
        __Context__: HasQuantityType,
    {
        type Quantity = <__Context__ as HasQuantityType>::Quantity;
    }
    impl<__Context__> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasScalarType,
        __Context__: HasQuantityType,
    {}
    impl<__Context__, __Components__, __Path__> QuantityTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasScalarType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasScalarType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
            + QuantityTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> QuantityTypeProvider<__Context__> for UseType<__Type__>
    where
        __Context__: HasScalarType,
        __Type__: From<<__Context__ as HasScalarType>::Scalar>,
    {
        type Quantity = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()> for UseType<__Type__>
    where
        __Context__: HasScalarType,
        __Type__: From<<__Context__ as HasScalarType>::Scalar>,
    {}
    impl<__Provider__, __Type__, __Context__> QuantityTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Context__: HasScalarType,
        __Type__: From<<__Context__ as HasScalarType>::Scalar>,
        __Provider__: TypeProvider<
            __Context__,
            QuantityTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Quantity = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Context__: HasScalarType,
        __Type__: From<<__Context__ as HasScalarType>::Scalar>,
        __Provider__: TypeProvider<
            __Context__,
            QuantityTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait HasLabelType<Kind> {
        type Label: Copy;
    }
    impl<__Context__, Kind> HasLabelType<Kind> for __Context__
    where
        __Context__: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <__Context__ as LabelTypeProvider<__Context__, Kind>>::Label;
    }
    ///Provider trait for [`HasLabelType`]. A provider imports this trait's component key, [`LabelTypeProviderComponent`], beside it.
    pub trait LabelTypeProvider<
        __Context__,
        Kind,
    >: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> {
        type Label: Copy;
    }
    impl<__Provider__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for __Provider__
    where
        __Provider__: DelegateComponent<LabelTypeProviderComponent>
            + IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>,
        <__Provider__ as DelegateComponent<
            LabelTypeProviderComponent,
        >>::Delegate: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <<__Provider__ as DelegateComponent<
            LabelTypeProviderComponent,
        >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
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
    impl<__Context__, Kind> LabelTypeProvider<__Context__, Kind> for UseContext
    where
        __Context__: HasLabelType<Kind>,
    {
        type Label = <__Context__ as HasLabelType<Kind>>::Label;
    }
    impl<
        __Context__,
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> for UseContext
    where
        __Context__: HasLabelType<Kind>,
    {}
    impl<
        __Context__,
        Kind,
        __Components__,
        __Path__,
    > LabelTypeProvider<__Context__, Kind> for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Kind)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
    }
    impl<
        __Context__,
        Kind,
        __Components__,
        __Path__,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Kind)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
            + LabelTypeProvider<__Context__, Kind>,
    {}
    impl<__Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for UseType<__Type__>
    where
        __Type__: Copy,
    {
        type Label = __Type__;
    }
    impl<
        __Type__,
        __Context__,
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for UseType<__Type__>
    where
        __Type__: Copy,
    {}
    impl<__Provider__, __Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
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
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    ///The trait for the `double` operation.
    pub trait Double: HasScalarType {
        ///The `double` operation.
        fn double(
            &self,
            scalar: <Self as HasScalarType>::Scalar,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasScalarType>::Scalar);
    }
    impl<__Context__> Double for __Context__
    where
        Self: HasScalarType,
    {
        fn double(
            &self,
            scalar: <Self as HasScalarType>::Scalar,
        ) -> (<Self as HasScalarType>::Scalar, <Self as HasScalarType>::Scalar) {
            (scalar, scalar)
        }
    }
    ///The trait for the `describe` operation.
    pub trait Describe: HasScalarType {
        ///The `describe` operation.
        fn describe(&self, _scalar: <Self as HasScalarType>::Scalar) -> String;
    }
    impl<__Context__> Describe for __Context__
    where
        Self: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
        Self: HasScalarType,
    {
        fn describe(&self, _scalar: <Self as HasScalarType>::Scalar) -> String {
            let name: &str = ::core::convert::AsRef::as_ref(
                HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
            );
            name.to_owned()
        }
    }
}
/// At a check.
pub mod checked {
    use cgp::prelude::*;
    use crate::types::scalar_type_provider::Scalar;
    pub struct Checked;
    impl DelegateComponent<Scalar> for Checked
    where
        TypeKey<Scalar>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for Checked
    where
        UseType<String>: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    trait __CanUseChecked<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseChecked<Scalar, ()> for Checked {}
}
/// At a call.
pub mod called {
    use cgp::prelude::*;
    use crate::types::Double;
    use crate::types::scalar_type_provider::Scalar;
    pub struct Called;
    impl DelegateComponent<Scalar> for Called
    where
        TypeKey<Scalar>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for Called
    where
        UseType<String>: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    pub fn run(called: &Called) {
        called.double(String::new());
    }
}
/// `Debug` has a message of its own.
pub mod no_debug {
    use cgp::core::error::error_type_provider::Error;
    use cgp::prelude::*;
    pub struct Failure;
    pub struct NoDebug;
    impl DelegateComponent<Error> for NoDebug
    where
        TypeKey<Error>: ::core::marker::Sized,
    {
        type Delegate = UseType<Failure>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
    for NoDebug
    where
        UseType<Failure>: IsProviderFor<Error, __Context__, __Params__>,
    {}
    trait __CanUseNoDebug<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseNoDebug<Error, ()> for NoDebug {}
}
/// The bound takes an argument.
pub mod converted {
    use cgp::prelude::*;
    use crate::types::quantity_type_provider::Quantity;
    use crate::types::scalar_type_provider::Scalar;
    pub struct Converted;
    impl DelegateComponent<Scalar> for Converted
    where
        TypeKey<Scalar>: ::core::marker::Sized,
    {
        type Delegate = UseType<f64>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for Converted
    where
        UseType<f64>: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    impl DelegateComponent<Quantity> for Converted
    where
        TypeKey<Quantity>: ::core::marker::Sized,
    {
        type Delegate = UseType<u8>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<Quantity, __Context__, __Params__> for Converted
    where
        UseType<u8>: IsProviderFor<Quantity, __Context__, __Params__>,
    {}
    trait __CanUseConverted<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseConverted<Scalar, ()> for Converted {}
    impl __CanUseConverted<Quantity, ()> for Converted {}
}
/// The trait takes an argument.
pub mod labeled {
    use cgp::prelude::*;
    use crate::types::label_type_provider::Label;
    pub struct Labeled;
    impl DelegateComponent<Label> for Labeled
    where
        TypeKey<Label>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
    for Labeled
    where
        UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
    {}
    trait __CanUseLabeled<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseLabeled<Label, u32> for Labeled {}
}
/// An entry that became a statement keeps its `UseType`.
pub mod wrapped {
    use cgp::core::error::error_type_provider::Error;
    use cgp::prelude::*;
    pub struct Wrapped;
    impl DelegateComponent<Error> for Wrapped
    where
        TypeKey<Error>: ::core::marker::Sized,
    {
        type Delegate = UseType<UseType<String>>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
    for Wrapped
    where
        UseType<UseType<String>>: IsProviderFor<Error, __Context__, __Params__>,
    {}
    trait __CanUseWrapped<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseWrapped<Error, ()> for Wrapped {}
}
/// A second mistake on the same context.
pub mod without_field {
    use cgp::prelude::*;
    use crate::types::Describe;
    use crate::types::scalar_type_provider::Scalar;
    pub struct WithoutField {
        pub title: String,
    }
    impl HasField<Symbol!("title")> for WithoutField {
        type Value = String;
        fn get_field(
            &self,
            key: ::core::marker::PhantomData<Symbol!("title")>,
        ) -> &Self::Value {
            &self.title
        }
    }
    impl HasFieldMut<Symbol!("title")> for WithoutField {
        fn get_field_mut(
            &mut self,
            key: ::core::marker::PhantomData<Symbol!("title")>,
        ) -> &mut Self::Value {
            &mut self.title
        }
    }
    impl DelegateComponent<Scalar> for WithoutField
    where
        TypeKey<Scalar>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Scalar, __Context__, __Params__>
    for WithoutField
    where
        UseType<String>: IsProviderFor<Scalar, __Context__, __Params__>,
    {}
    pub fn run(without_field: &WithoutField) {
        without_field.describe(String::new());
    }
}
fn main() {}
