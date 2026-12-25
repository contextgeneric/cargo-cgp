#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call an undeclared trait on the context, while the function bounds
//! another parameter by that trait.
//!
//! The tool takes a trait for declared when any bound of the impl names it, whatever type the bound
//! is on. So `where Friend: CanGreet` hides the missing `#[uses(CanGreet)]`, and rustc's `E0599`
//! stays on the call through `self`. `shout_both` does the same with the trait of a `#[cgp_fn]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        __Context__::greet(self)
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
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        __Context__::greet(__context__)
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
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
///The trait for the `greet_both` operation.
pub trait GreetBoth<Friend> {
    ///The `greet_both` operation.
    fn greet_both(&self, friend: &Friend);
}
impl<__Context__, Friend> GreetBoth<Friend> for __Context__
where
    Friend: CanGreet,
{
    fn greet_both(&self, friend: &Friend) {
        friend.greet();
        self.greet();
    }
}
///The trait for the `shout` operation.
pub trait Shout {
    ///The `shout` operation.
    fn shout(&self);
}
impl<__Context__> Shout for __Context__
where
    Self: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn shout(&self) {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        );
        {
            ::std::io::_print(format_args!("{0}!\n", name));
        };
    }
}
///The trait for the `shout_both` operation.
pub trait ShoutBoth<Friend> {
    ///The `shout_both` operation.
    fn shout_both(&self, friend: &Friend);
}
impl<__Context__, Friend> ShoutBoth<Friend> for __Context__
where
    Friend: Shout,
{
    fn shout_both(&self, friend: &Friend) {
        friend.shout();
        self.shout();
    }
}
fn main() {}
