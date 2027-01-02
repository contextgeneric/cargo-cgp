#![feature(prelude_import)]
//! `#[cgp_fn]` and `#[cgp_impl]` bodies that call an undeclared trait on the context behind an
//! `Arc`, a `Box`, and an `Rc` of a `Box`.
//!
//! The compiler looks through these pointers for a method, so `#[uses(CanGreet)]` lets each call
//! resolve, and the tool reports a `[CGP-E030]` for each.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::rc::Rc;
use std::sync::Arc;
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
pub trait CanWelcome {
    fn welcome(&self) -> u32;
}
impl<__Context__> CanWelcome for __Context__
where
    __Context__: Welcomer<__Context__>,
{
    fn welcome(&self) -> u32 {
        <__Context__ as Welcomer<__Context__>>::welcome(self)
    }
}
///Provider trait for [`CanWelcome`]. A provider imports this trait's component key, [`WelcomerComponent`], beside it.
pub trait Welcomer<__Context__>: IsProviderFor<WelcomerComponent, __Context__, ()> {
    fn welcome(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Welcomer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WelcomerComponent>
        + IsProviderFor<WelcomerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        WelcomerComponent,
    >>::Delegate: Welcomer<__Context__>,
{
    fn welcome(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            WelcomerComponent,
        >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
    }
}
///Component marker for [`CanWelcome`].
pub struct WelcomerComponent;
impl<__Context__> Welcomer<__Context__> for UseContext
where
    __Context__: CanWelcome,
{
    fn welcome(__context__: &__Context__) -> u32 {
        <__Context__ as CanWelcome>::welcome(__context__)
    }
}
impl<__Context__> IsProviderFor<WelcomerComponent, __Context__, ()> for UseContext
where
    __Context__: CanWelcome,
{}
impl<__Context__, __Components__, __Path__> Welcomer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Welcomer<__Context__>,
{
    fn welcome(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WelcomerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WelcomerComponent, __Context__, ()>
        + Welcomer<__Context__>,
{}
///The trait for the `greet_shared` operation.
pub trait GreetShared {
    ///The `greet_shared` operation.
    fn greet_shared(&self) -> u32;
}
impl<__Context__> GreetShared for __Context__
where
    Self: Clone,
{
    fn greet_shared(&self) -> u32 {
        Arc::new(self.clone()).greet()
    }
}
///The trait for the `greet_boxed` operation.
pub trait GreetBoxed {
    ///The `greet_boxed` operation.
    fn greet_boxed(self: Box<Self>) -> u32;
}
impl<__Context__> GreetBoxed for __Context__ {
    fn greet_boxed(self: Box<Self>) -> u32 {
        self.greet()
    }
}
impl<__Context__> Welcomer<__Context__> for WelcomeThroughPointers
where
    __Context__: Clone,
{
    fn welcome(__context__: &__Context__) -> u32 {
        let shared: Rc<Box<__Context__>> = Rc::new(Box::new(__context__.clone()));
        (&shared).greet()
    }
}
impl<__Context__> IsProviderFor<WelcomerComponent, __Context__, ()>
for WelcomeThroughPointers
where
    __Context__: Clone,
{}
///Provider `WelcomeThroughPointers` for [`Welcomer`].
pub struct WelcomeThroughPointers;
fn main() {}
