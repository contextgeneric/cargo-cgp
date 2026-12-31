#![feature(prelude_import)]
//! `#[cgp_fn]` and `#[cgp_impl]` bodies that call an undeclared trait on a value that is not the
//! context, where no annotation or signature gives the type.
//!
//! The values are an `Option` of a parameter, a `String`, what a getter of the context returns, and
//! the context inside another type. `#[uses]` fixes none of them, so the tool leaves rustc's
//! errors, which name the type of each value. It drops only their suggestion of a call without the
//! value, such as `String::greet()`. The provider trait's function is what rustc found, and that
//! call gives it no context.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u32;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u32 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
///The trait for the `greet_first` operation.
pub trait GreetFirst<Friend> {
    ///The `greet_first` operation.
    fn greet_first(&self, friends: &[Friend]) -> u32;
}
impl<__Context__, Friend> GreetFirst<Friend> for __Context__
where
    Friend: CanGreet,
{
    fn greet_first(&self, friends: &[Friend]) -> u32 {
        friends.first().greet()
    }
}
///The trait for the `greet_text` operation.
pub trait GreetText<Friend> {
    ///The `greet_text` operation.
    fn greet_text(&self, friend: Friend) -> u32;
}
impl<__Context__, Friend> GreetText<Friend> for __Context__
where
    Friend: CanGreet,
{
    fn greet_text(&self, friend: Friend) -> u32 {
        String::new().greet() + friend.greet()
    }
}
///The trait for the `greet_name` operation.
pub trait GreetName {
    ///The `greet_name` operation.
    fn greet_name(&self) -> u32;
}
impl<__Context__> GreetName for __Context__
where
    Self: HasName,
{
    fn greet_name(&self) -> u32 {
        self.name().greet()
    }
}
///The trait for the `greet_wrapped` operation.
pub trait GreetWrapped {
    ///The `greet_wrapped` operation.
    fn greet_wrapped(&self) -> u32;
}
impl<__Context__> GreetWrapped for __Context__ {
    fn greet_wrapped(&self) -> u32 {
        Some(self).greet()
    }
}
impl<__Context__> Greeter<__Context__> for GreetParts
where
    __Context__: HasName,
{
    fn greet(__context__: &__Context__) -> u32 {
        __context__.name().greet() + Some(__context__).greet()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetParts
where
    __Context__: HasName,
{}
///Provider `GreetParts` for [`Greeter`].
pub struct GreetParts;
fn main() {}
