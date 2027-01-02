#![feature(prelude_import)]
//! Names that do not resolve on contexts with parameters, beside contexts of the same type or of a
//! similar name that are wired to a cycle.
//!
//! `List<Vec<T>>` has an undeclared provider, and `List<u32>` and `ListStore<Vec<u8>>` lead back to
//! themselves. `Shop<T>` has a misspelled key, and `Shop<u32>` wires the component itself.
//! `Robot<Vec<T>>` has the same misspelled key, and `Robot<Vec<u32>>` joins a namespace. Each cycle
//! has a cause of its own, so each has to stay reported, as `[CGP-E020]`.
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
impl<__Context__> Greeter<__Context__> for GreetAgain
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        __context__.greet();
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetAgain
where
    __Context__: CanGreet,
{}
///Provider `GreetAgain` for [`Greeter`].
pub struct GreetAgain;
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct List<T>(pub T);
impl<T> DelegateComponent<GreeterComponent> for List<Vec<T>> {
    type Delegate = GreetHi;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for List<Vec<T>>
where
    GreetHi: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for List<u32> {
    type Delegate = GreetAgain;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for List<u32>
where
    GreetAgain: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_list(list: List<u32>) {
    list.greet();
}
pub struct ListStore<T>(pub T);
impl<T> DelegateComponent<GreeterComponent> for ListStore<T> {
    type Delegate = GreetAgain;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for ListStore<T>
where
    GreetAgain: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_store(store: ListStore<Vec<u8>>) {
    store.greet();
}
pub struct Shop<T>(pub T);
impl<T> DelegateComponent<GreeterComponet> for Shop<T> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponet, __Context__, __Params__> for Shop<T>
where
    GreetHello: IsProviderFor<GreeterComponet, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Shop<u32> {
    type Delegate = GreetAgain;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop<u32>
where
    GreetAgain: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_shop(shop: Shop<u32>) {
    shop.greet();
}
///Wiring table for the `GreetingNamespace` namespace.
pub struct __GreetingNamespaceComponents;
///The `GreetingNamespace` namespace's wiring table.
pub trait GreetingNamespace<__Table__> {
    ///The provider table the `GreetingNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> GreetingNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetAgain;
}
pub struct Robot<T>(pub T);
impl<T> DelegateComponent<GreeterComponet> for Robot<Vec<T>> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponet, __Context__, __Params__> for Robot<Vec<T>>
where
    GreetHello: IsProviderFor<GreeterComponet, __Context__, __Params__>,
{}
impl<__Key__, __Value__> DelegateComponent<__Key__> for Robot<Vec<u32>>
where
    __Key__: GreetingNamespace<Robot<Vec<u32>>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for Robot<Vec<u32>>
where
    __Key__: GreetingNamespace<Robot<Vec<u32>>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
pub fn greet_robot(robot: Robot<Vec<u32>>) {
    robot.greet();
}
fn main() {}
