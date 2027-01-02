#![feature(prelude_import)]
//! Two abstract types used in one provider, neither of them imported with `#[use_type]`.
//!
//! rustc reports an `E0220` for each type. The tool reports a second use of one type in an impl
//! once, as `self_error_used_twice` shows. These are two types, which need two imports, so each one
//! gets its own `[CGP-E035]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasNameType {
    type Name;
}
impl<__Context__> HasNameType for __Context__
where
    __Context__: NameTypeProvider<__Context__>,
{
    type Name = <__Context__ as NameTypeProvider<__Context__>>::Name;
}
///Provider trait for [`HasNameType`]. A provider imports this trait's component key, [`NameTypeProviderComponent`], beside it.
pub trait NameTypeProvider<
    __Context__,
>: IsProviderFor<NameTypeProviderComponent, __Context__, ()> {
    type Name;
}
impl<__Provider__, __Context__> NameTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NameTypeProviderComponent>
        + IsProviderFor<NameTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
mod __has_name_type {
    ///Component marker for [`HasNameType`](super::HasNameType).
    pub struct NameTypeProviderComponent;
    ///The short name of the key of [`HasNameType`](super::HasNameType), for a `type` statement.
    pub mod name_type_provider {
        ///The short name of [`NameTypeProviderComponent`](super::NameTypeProviderComponent), for a `type` statement.
        pub type Name = super::NameTypeProviderComponent;
    }
}
pub use __has_name_type::NameTypeProviderComponent;
pub use __has_name_type::name_type_provider;
impl IsTypeComponent for name_type_provider::Name {}
impl<__Context__> NameTypeProvider<__Context__> for UseContext
where
    __Context__: HasNameType,
{
    type Name = <__Context__ as HasNameType>::Name;
}
impl<__Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasNameType,
{}
impl<__Context__, __Components__, __Path__> NameTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NameTypeProviderComponent, __Context__, ()>
        + NameTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> NameTypeProvider<__Context__> for UseType<__Type__> {
    type Name = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> NameTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{
    type Name = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{}
pub trait HasGreetingType {
    type Greeting;
}
impl<__Context__> HasGreetingType for __Context__
where
    __Context__: GreetingTypeProvider<__Context__>,
{
    type Greeting = <__Context__ as GreetingTypeProvider<__Context__>>::Greeting;
}
///Provider trait for [`HasGreetingType`]. A provider imports this trait's component key, [`GreetingTypeProviderComponent`], beside it.
pub trait GreetingTypeProvider<
    __Context__,
>: IsProviderFor<GreetingTypeProviderComponent, __Context__, ()> {
    type Greeting;
}
impl<__Provider__, __Context__> GreetingTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreetingTypeProviderComponent>
        + IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreetingTypeProviderComponent,
    >>::Delegate: GreetingTypeProvider<__Context__>,
{
    type Greeting = <<__Provider__ as DelegateComponent<
        GreetingTypeProviderComponent,
    >>::Delegate as GreetingTypeProvider<__Context__>>::Greeting;
}
mod __has_greeting_type {
    ///Component marker for [`HasGreetingType`](super::HasGreetingType).
    pub struct GreetingTypeProviderComponent;
    ///The short name of the key of [`HasGreetingType`](super::HasGreetingType), for a `type` statement.
    pub mod greeting_type_provider {
        ///The short name of [`GreetingTypeProviderComponent`](super::GreetingTypeProviderComponent), for a `type` statement.
        pub type Greeting = super::GreetingTypeProviderComponent;
    }
}
pub use __has_greeting_type::GreetingTypeProviderComponent;
pub use __has_greeting_type::greeting_type_provider;
impl IsTypeComponent for greeting_type_provider::Greeting {}
impl<__Context__> GreetingTypeProvider<__Context__> for UseContext
where
    __Context__: HasGreetingType,
{
    type Greeting = <__Context__ as HasGreetingType>::Greeting;
}
impl<__Context__> IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasGreetingType,
{}
impl<__Context__, __Components__, __Path__> GreetingTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: GreetingTypeProvider<__Context__>,
{
    type Greeting = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as GreetingTypeProvider<__Context__>>::Greeting;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>
        + GreetingTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> GreetingTypeProvider<__Context__> for UseType<__Type__> {
    type Greeting = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> GreetingTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        GreetingTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Greeting = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<GreetingTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        GreetingTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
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
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {
        let _name: Option<__Context__::Name> = None;
        let _greeting: Option<__Context__::Greeting> = None;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
fn main() {}
