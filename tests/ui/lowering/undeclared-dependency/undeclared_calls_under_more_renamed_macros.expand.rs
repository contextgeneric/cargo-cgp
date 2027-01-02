#![feature(prelude_import)]
//! Undeclared calls in a `#[cgp_module]` and in a provider that names its context, under renamed
//! macros.
//!
//! The tool knows each macro by its definition, so both calls get a `[CGP-E030]`, as in
//! [`undeclared_items_under_renamed_macros`](undeclared_items_under_renamed_macros.rs).
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::{cgp_impl as provider_impl, cgp_module as context_module, *};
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
pub trait CanCount {
    fn count(&self) -> u32;
}
impl<__Context__> CanCount for __Context__
where
    __Context__: Counter<__Context__>,
{
    fn count(&self) -> u32 {
        <__Context__ as Counter<__Context__>>::count(self)
    }
}
///Provider trait for [`CanCount`]. A provider imports this trait's component key, [`CounterComponent`], beside it.
pub trait Counter<__Context__>: IsProviderFor<CounterComponent, __Context__, ()> {
    fn count(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Counter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CounterComponent>
        + IsProviderFor<CounterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CounterComponent,
    >>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
///Component marker for [`CanCount`].
pub struct CounterComponent;
impl<__Context__> Counter<__Context__> for UseContext
where
    __Context__: CanCount,
{
    fn count(__context__: &__Context__) -> u32 {
        <__Context__ as CanCount>::count(__context__)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for UseContext
where
    __Context__: CanCount,
{}
impl<__Context__, __Components__, __Path__> Counter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CounterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CounterComponent, __Context__, ()>
        + Counter<__Context__>,
{}
mod waves {
    use super::CanGreet;
    ///The trait for the `waves` module.
    pub trait Waves {
        ///The `wave` operation.
        fn wave(&self) -> u32;
    }
    impl<__Context__> Waves for __Context__ {
        fn wave(&self) -> u32 {
            self.greet() * 2
        }
    }
}
pub use waves::*;
impl<Context> Counter<Context> for CountGreets {
    fn count(__context__: &Context) -> u32 {
        __context__.greet()
    }
}
impl<Context> IsProviderFor<CounterComponent, Context, ()> for CountGreets {}
///Provider `CountGreets` for [`Counter`].
pub struct CountGreets;
fn main() {}
