#![feature(prelude_import)]
//! A hand-written wrapper impl on a foreign type that holds the context, whose trait has two
//! supertraits that each reach another failing CGP consumer trait.
//!
//! `Box<App>` has the two route traits through blanket impls, each of which needs a consumer trait
//! of `App`, and `App` lacks the field that each provider reads. The wrapper-chain anchor descends
//! both supertraits of `CanAddRoutes` and merges what it reaches: one block lists both missing
//! fields, and its tree branches below `CanAddRoutes`.
//!
//! See cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
pub trait CanSayFarewell {
    fn say_farewell(&self) -> String;
}
impl<__Context__> CanSayFarewell for __Context__
where
    __Context__: FarewellSayer<__Context__>,
{
    fn say_farewell(&self) -> String {
        <__Context__ as FarewellSayer<__Context__>>::say_farewell(self)
    }
}
///Provider trait for [`CanSayFarewell`]. A provider imports this trait's component key, [`FarewellSayerComponent`], beside it.
pub trait FarewellSayer<
    __Context__,
>: IsProviderFor<FarewellSayerComponent, __Context__, ()> {
    fn say_farewell(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> FarewellSayer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FarewellSayerComponent>
        + IsProviderFor<FarewellSayerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FarewellSayerComponent,
    >>::Delegate: FarewellSayer<__Context__>,
{
    fn say_farewell(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            FarewellSayerComponent,
        >>::Delegate as FarewellSayer<__Context__>>::say_farewell(__context__)
    }
}
///Component marker for [`CanSayFarewell`].
pub struct FarewellSayerComponent;
impl<__Context__> FarewellSayer<__Context__> for UseContext
where
    __Context__: CanSayFarewell,
{
    fn say_farewell(__context__: &__Context__) -> String {
        <__Context__ as CanSayFarewell>::say_farewell(__context__)
    }
}
impl<__Context__> IsProviderFor<FarewellSayerComponent, __Context__, ()> for UseContext
where
    __Context__: CanSayFarewell,
{}
impl<__Context__, __Components__, __Path__> FarewellSayer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: FarewellSayer<__Context__>,
{
    fn say_farewell(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as FarewellSayer<__Context__>>::say_farewell(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FarewellSayerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FarewellSayerComponent, __Context__, ()>
        + FarewellSayer<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetByName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn greet(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0}!", name))
        })
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetByName` for [`Greeter`].
pub struct GreetByName;
impl<__Context__> FarewellSayer<__Context__> for SayFarewellByTitle
where
    __Context__: HasField<Symbol!("title"), Value: ::core::convert::AsRef<str>>,
{
    fn say_farewell(__context__: &__Context__) -> String {
        let title: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("title")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Goodbye, {0}!", title))
        })
    }
}
impl<__Context__> IsProviderFor<FarewellSayerComponent, __Context__, ()>
for SayFarewellByTitle
where
    __Context__: HasField<Symbol!("title"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `SayFarewellByTitle` for [`FarewellSayer`].
pub struct SayFarewellByTitle;
pub struct App {
    pub age: u8,
}
impl HasField<Symbol!("age")> for App {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetByName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetByName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FarewellSayerComponent> for App {
    type Delegate = SayFarewellByTitle;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FarewellSayerComponent, __Context__, __Params__> for App
where
    SayFarewellByTitle: IsProviderFor<FarewellSayerComponent, __Context__, __Params__>,
{}
pub trait CanAddGreetRoute {}
impl<Context: CanGreet> CanAddGreetRoute for Box<Context> {}
pub trait CanAddFarewellRoute {}
impl<Context: CanSayFarewell> CanAddFarewellRoute for Box<Context> {}
pub trait CanAddRoutes: CanAddGreetRoute + CanAddFarewellRoute {}
impl CanAddRoutes for Box<App> {}
fn main() {}
