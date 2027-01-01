#![feature(prelude_import)]
//! A field that is read by value as an abstract type that has to be `Copy`, on a context that binds
//! the type to `String`.
//!
//! The type is the mistake, and a clone of the field would leave it. `App` is checked, and its
//! provider also reads `name` as a plain `String`, which is a mistake of its own. `Called` reads
//! the one field in a `#[cgp_fn]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
impl<__Type__, __Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
for UseType<__Type__>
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
pub trait CanRead {
    fn read(&self);
}
impl<__Context__> CanRead for __Context__
where
    __Context__: Reader<__Context__>,
{
    fn read(&self) {
        <__Context__ as Reader<__Context__>>::read(self)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<__Context__>: IsProviderFor<ReaderComponent, __Context__, ()> {
    fn read(__context__: &__Context__);
}
impl<__Provider__, __Context__> Reader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent>
        + IsProviderFor<ReaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ReaderComponent>>::Delegate: Reader<__Context__>,
{
    fn read(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate as Reader<__Context__>>::read(__context__)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent;
impl<__Context__> Reader<__Context__> for UseContext
where
    __Context__: CanRead,
{
    fn read(__context__: &__Context__) {
        <__Context__ as CanRead>::read(__context__)
    }
}
impl<__Context__> IsProviderFor<ReaderComponent, __Context__, ()> for UseContext
where
    __Context__: CanRead,
{}
impl<__Context__, __Components__, __Path__> Reader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<__Context__>,
{
    fn read(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reader<__Context__>>::read(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ReaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ReaderComponent, __Context__, ()> + Reader<__Context__>,
{}
impl<__Context__> Reader<__Context__> for ReadBoth
where
    CopyField: ValueGetter<
        __Context__,
        Symbol!("scalar"),
        Value = <__Context__ as HasScalarType>::Scalar,
    >,
    CopyField: ValueGetter<__Context__, Symbol!("name"), Value = String>,
    __Context__: HasScalarType,
{
    fn read(__context__: &__Context__) {
        let scalar: <__Context__ as HasScalarType>::Scalar = <CopyField as ValueGetter<
            __Context__,
            Symbol!("scalar"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let name: String = <CopyField as ValueGetter<
            __Context__,
            Symbol!("name"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let _ = (scalar, name);
    }
}
impl<__Context__> IsProviderFor<ReaderComponent, __Context__, ()> for ReadBoth
where
    CopyField: ValueGetter<
        __Context__,
        Symbol!("scalar"),
        Value = <__Context__ as HasScalarType>::Scalar,
    >,
    CopyField: ValueGetter<__Context__, Symbol!("name"), Value = String>,
    __Context__: HasScalarType,
{}
///Provider `ReadBoth` for [`Reader`].
pub struct ReadBoth;
pub struct App {
    pub scalar: String,
    pub name: String,
}
impl HasField<Symbol!("scalar")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("scalar")>,
    ) -> &Self::Value {
        &self.scalar
    }
}
impl HasFieldMut<Symbol!("scalar")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("scalar")>,
    ) -> &mut Self::Value {
        &mut self.scalar
    }
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl DelegateComponent<ReaderComponent> for App {
    type Delegate = ReadBoth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReaderComponent, __Context__, __Params__> for App
where
    ReadBoth: IsProviderFor<ReaderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ScalarTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReaderComponent, ()> for App {}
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
pub struct Called {
    pub scalar: String,
}
impl HasField<Symbol!("scalar")> for Called {
    type Value = String;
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
impl DelegateComponent<ScalarTypeProviderComponent> for Called {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__> for Called
where
    UseType<String>: IsProviderFor<ScalarTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {
    let called = Called { scalar: String::new() };
    called.double();
}
