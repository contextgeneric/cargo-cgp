#![feature(prelude_import)]
//! A wiring key and a wiring value written by a path whose module lacks the name.
//!
//! `parts` declares neither `GreeterComponent` nor `LeaveNow`. The path is the program's own, so
//! rustc's `E0425`, which names the module, already says where the name is missing. The tool words
//! a name in a module only for a provider header, whose key the macro derives, and leaves these
//! two.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub mod parts {}
pub struct Person;
impl DelegateComponent<parts::GreeterComponent> for Person {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<parts::GreeterComponent, __Context__, __Params__> for Person
where
    GreetHello: IsProviderFor<parts::GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FarewellComponent> for Person {
    type Delegate = parts::LeaveNow;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FarewellComponent, __Context__, __Params__> for Person
where
    parts::LeaveNow: IsProviderFor<FarewellComponent, __Context__, __Params__>,
{}
fn main() {}
