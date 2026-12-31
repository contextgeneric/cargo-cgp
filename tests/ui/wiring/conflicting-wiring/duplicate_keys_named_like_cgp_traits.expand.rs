#![feature(prelude_import)]
//! Keys that are wired twice, where the name of a type starts with that of one of CGP's traits.
//!
//! An entry gives an impl of `DelegateComponent` and one of `IsProviderFor`, so a repeated key is
//! two errors, and the tool reports the first and drops the second. The context
//! `IsProviderForApp`, the key `IsProviderForKey`, and the key `DelegateComponentKey` of a
//! namespace put such a name into a message on another trait. Each of the three tables has one
//! repeated key, so each must show one conflict.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Greeter<__Context__> for GreetGoodbye {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetGoodbye {}
///Provider `GreetGoodbye` for [`Greeter`].
pub struct GreetGoodbye;
pub struct IsProviderForApp;
impl DelegateComponent<GreeterComponent> for IsProviderForApp {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for IsProviderForApp
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for IsProviderForApp {
    type Delegate = GreetGoodbye;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for IsProviderForApp
where
    GreetGoodbye: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct IsProviderForKey;
pub struct App;
impl DelegateComponent<IsProviderForKey> for App {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<IsProviderForKey, __Context__, __Params__> for App
where
    GreetHello: IsProviderFor<IsProviderForKey, __Context__, __Params__>,
{}
impl DelegateComponent<IsProviderForKey> for App {
    type Delegate = GreetGoodbye;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<IsProviderForKey, __Context__, __Params__> for App
where
    GreetGoodbye: IsProviderFor<IsProviderForKey, __Context__, __Params__>,
{}
pub struct DelegateComponentKey;
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> AppNamespace<__Table__> for DelegateComponentKey {
    type Delegate = GreetHello;
}
impl<__Table__> AppNamespace<__Table__> for DelegateComponentKey {
    type Delegate = GreetGoodbye;
}
fn main() {}
