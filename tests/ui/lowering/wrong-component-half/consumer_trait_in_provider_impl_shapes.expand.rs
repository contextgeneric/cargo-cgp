#![feature(prelude_import)]
//! `#[cgp_impl]` headers that name the consumer trait, for each kind of provider and with a context
//! that the header names.
//!
//! The tool words the mistake for a struct or an enum of the program. It leaves rustc's errors on
//! the others. The header of `GreetExplicit` names its context, so the impl lacks the parameter by
//! which the tool knows a `#[cgp_impl]`. `GreetAlias` is an alias of the provider and not a type of
//! its own. `GreetMissing` is not declared, which is `[CGP-E038]`, and the header's mistake stays
//! beside it.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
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
pub enum GreetEnum {}
impl<__Context__> CanGreet<__Context__> for GreetEnum {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetEnum {}
impl<Context> CanGreet<Context> for GreetExplicit {
    fn greet(__context__: &Context) {}
}
impl<Context> IsProviderFor<CanGreetComponent, Context, ()> for GreetExplicit {}
///Provider `GreetExplicit` for [`CanGreet`].
pub struct GreetExplicit;
pub struct GreetHello;
pub type GreetAlias = GreetHello;
impl<__Context__> CanGreet<__Context__> for GreetAlias {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetAlias {}
impl<__Context__> CanGreet<__Context__> for GreetMissing {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetMissing {}
fn main() {}
