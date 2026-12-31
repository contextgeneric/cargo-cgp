#![feature(prelude_import)]
//! Provider-trait impls without `#[cgp_provider]`, for each kind of provider, and a trait of the
//! program that asks for the same marker.
//!
//! `GreetEnum` is an enum, and `SayGoodbye` has its marker for another component alone. Both are
//! `[CGP-E039]`. The tool words the mistake for a struct, an enum, or a union by its own name, so a
//! tuple, `u32`, and an alias keep the `[CGP-E002]` of the text rewrite. `Marked` is an ordinary
//! trait with `IsProviderFor` as its supertrait, so an impl of it is no provider's.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::IsProviderFor;
use cgp::prelude::*;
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
pub trait CanLeave {
    fn leave(&self);
}
impl<__Context__> CanLeave for __Context__
where
    __Context__: Farewell<__Context__>,
{
    fn leave(&self) {
        <__Context__ as Farewell<__Context__>>::leave(self)
    }
}
///Provider trait for [`CanLeave`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
    fn leave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FarewellComponent>
        + IsProviderFor<FarewellComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FarewellComponent,
    >>::Delegate: Farewell<__Context__>,
{
    fn leave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate as Farewell<__Context__>>::leave(__context__)
    }
}
///Component marker for [`CanLeave`].
pub struct FarewellComponent;
impl<__Context__> Farewell<__Context__> for UseContext
where
    __Context__: CanLeave,
{
    fn leave(__context__: &__Context__) {
        <__Context__ as CanLeave>::leave(__context__)
    }
}
impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
where
    __Context__: CanLeave,
{}
impl<__Context__, __Components__, __Path__> Farewell<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
{
    fn leave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Farewell<__Context__>>::leave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FarewellComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
        + Farewell<__Context__>,
{}
pub enum GreetEnum {}
impl<Context> Greeter<Context> for GreetEnum {
    fn greet(_context: &Context) {}
}
impl<__Context__> Farewell<__Context__> for SayGoodbye {
    fn leave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for SayGoodbye {}
///Provider `SayGoodbye` for [`Farewell`].
pub struct SayGoodbye;
impl<Context> Greeter<Context> for SayGoodbye {
    fn greet(_context: &Context) {}
}
impl<Context> Greeter<Context> for (u8, u8) {
    fn greet(_context: &Context) {}
}
impl<Context> Greeter<Context> for u32 {
    fn greet(_context: &Context) {}
}
pub struct GreetHello;
pub type GreetAlias = GreetHello;
impl<Context> Greeter<Context> for GreetAlias {
    fn greet(_context: &Context) {}
}
pub struct OwnKey;
pub trait Marked: IsProviderFor<OwnKey, (), ()> {}
pub struct Unrelated;
impl Marked for Unrelated {}
fn main() {}
