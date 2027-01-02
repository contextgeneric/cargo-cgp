#![feature(prelude_import)]
//! Requirements and providers that hold types of other modules.
//!
//! The tool writes each type by its own name, as `HasErrorTypeFor<Network>` and
//! `WaveWith<Inner, Circle>`. The first is an abstract type whose trait takes a parameter, so the
//! help declares it with `#[uses]` instead of importing it with `#[use_type]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasErrorTypeFor<Tag> {
    type Fault;
}
impl<__Context__, Tag> HasErrorTypeFor<Tag> for __Context__
where
    __Context__: FaultTypeProvider<__Context__, Tag>,
{
    type Fault = <__Context__ as FaultTypeProvider<__Context__, Tag>>::Fault;
}
///Provider trait for [`HasErrorTypeFor`]. A provider imports this trait's component key, [`FaultTypeProviderComponent`], beside it.
pub trait FaultTypeProvider<
    __Context__,
    Tag,
>: IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)> {
    type Fault;
}
impl<__Provider__, __Context__, Tag> FaultTypeProvider<__Context__, Tag> for __Provider__
where
    __Provider__: DelegateComponent<FaultTypeProviderComponent>
        + IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)>,
    <__Provider__ as DelegateComponent<
        FaultTypeProviderComponent,
    >>::Delegate: FaultTypeProvider<__Context__, Tag>,
{
    type Fault = <<__Provider__ as DelegateComponent<
        FaultTypeProviderComponent,
    >>::Delegate as FaultTypeProvider<__Context__, Tag>>::Fault;
}
mod __has_error_type_for {
    ///Component marker for [`HasErrorTypeFor`](super::HasErrorTypeFor).
    pub struct FaultTypeProviderComponent;
    ///The short name of the key of [`HasErrorTypeFor`](super::HasErrorTypeFor), for a `type` statement.
    pub mod fault_type_provider {
        ///The short name of [`FaultTypeProviderComponent`](super::FaultTypeProviderComponent), for a `type` statement.
        pub type Fault = super::FaultTypeProviderComponent;
    }
}
pub use __has_error_type_for::FaultTypeProviderComponent;
pub use __has_error_type_for::fault_type_provider;
impl IsTypeComponent for fault_type_provider::Fault {}
impl<__Context__, Tag> FaultTypeProvider<__Context__, Tag> for UseContext
where
    __Context__: HasErrorTypeFor<Tag>,
{
    type Fault = <__Context__ as HasErrorTypeFor<Tag>>::Fault;
}
impl<__Context__, Tag> IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)>
for UseContext
where
    __Context__: HasErrorTypeFor<Tag>,
{}
impl<__Context__, Tag, __Components__, __Path__> FaultTypeProvider<__Context__, Tag>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Tag)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
    >>::Delegate: FaultTypeProvider<__Context__, Tag>,
{
    type Fault = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
    >>::Delegate as FaultTypeProvider<__Context__, Tag>>::Fault;
}
impl<
    __Context__,
    Tag,
    __Components__,
    __Path__,
> IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Tag)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
    >>::Delegate: IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)>
        + FaultTypeProvider<__Context__, Tag>,
{}
impl<__Type__, __Context__, Tag> FaultTypeProvider<__Context__, Tag>
for UseType<__Type__> {
    type Fault = __Type__;
}
impl<
    __Type__,
    __Context__,
    Tag,
> IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)> for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__, Tag> FaultTypeProvider<__Context__, Tag>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = __Type__>,
{
    type Fault = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
    Tag,
> IsProviderFor<FaultTypeProviderComponent, __Context__, (Tag)>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = __Type__>,
{}
pub mod tags {
    pub struct Network;
}
pub trait CanGreet: HasErrorTypeFor<tags::Network> {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: HasErrorTypeFor<tags::Network>,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorTypeFor<tags::Network>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub mod shapes {
    pub struct Circle;
}
pub struct WaveWith<Inner, Shape>(pub core::marker::PhantomData<(Inner, Shape)>);
pub trait CanWave: HasName {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: HasName,
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()>
where
    __Context__: HasName,
{
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Context__: HasName,
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaverComponent;
impl<__Context__> Waver<__Context__> for UseContext
where
    __Context__: HasName,
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: HasName,
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasName,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasName,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
impl<__Context__, Inner> Waver<__Context__> for WaveWith<Inner, shapes::Circle> {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Inner> IsProviderFor<WaverComponent, __Context__, ()>
for WaveWith<Inner, shapes::Circle> {}
fn main() {}
