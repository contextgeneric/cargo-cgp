#![feature(prelude_import)]
//! A component that requires two traits of one name, and one trait for two types of one name.
//!
//! The message writes each without its module, as `HasTag`, `HasTag`, `TagFor<Red>`, and
//! `TagFor<Red>`. A declaration in that form does not compile, so the tool gives no help. The
//! provider has to write `#[uses(one::HasTag, two::HasTag, TagFor<one::Red>, TagFor<two::Red>)]`.
//! The four are different requirements, so none of them may be left out as a repeat.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod one {
    pub struct Red;
    pub trait HasTag {}
}
pub mod two {
    pub struct Red;
    pub trait HasTag {}
}
pub trait TagFor<T> {}
pub trait CanGreet: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red> {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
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
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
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
    __Context__: one::HasTag + two::HasTag + TagFor<one::Red> + TagFor<two::Red>,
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
fn main() {}
