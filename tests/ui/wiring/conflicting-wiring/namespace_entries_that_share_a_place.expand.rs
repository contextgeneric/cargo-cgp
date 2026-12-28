#![feature(prelude_import)]
//! Conflicts of a namespace's entry that shares its place with entries of other namespaces.
//!
//! A macro of the program writes its entries at one place, so the caret does not tell which of them
//! collides. The tool takes the one that overlaps the entry at rustc's other label, or the two at
//! the caret that overlap when rustc marks no other place.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Greeter<__Context__> for GreetBye {
    fn greet(__context__: &__Context__) -> String {
        "bye".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBye {}
///Provider `GreetBye` for [`Greeter`].
pub struct GreetBye;
pub trait CanWave {
    fn wave(&self) -> String;
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) -> String {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaverComponent;
impl<__Context__> Waver<__Context__> for UseContext
where
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) -> String {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
macro_rules! register {
    ($namespace:ident, $key:ident) => {
        cgp_namespace! { $namespace { GreeterComponent : GreetHello, @ app.$key :
        GreetHello, } }
    };
}
///Wiring table for the `ShopNamespace` namespace.
pub struct __ShopNamespaceComponents;
///The `ShopNamespace` namespace's wiring table.
pub trait ShopNamespace<__Table__> {
    ///The provider table the `ShopNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> ShopNamespace<__Table__> for WaverComponent {
    type Delegate = GreetHello;
}
///Wiring table for the `MallNamespace` namespace.
pub struct __MallNamespaceComponents;
///The `MallNamespace` namespace's wiring table.
pub trait MallNamespace<__Table__> {
    ///The provider table the `MallNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> MallNamespace<__Table__> for WaverComponent {
    type Delegate = GreetHello;
}
impl<__Table__> ShopNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__, __Wildcard__> ShopNamespace<__Table__>
for PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>> {
    type Delegate = GreetHello;
}
impl<__Table__> MallNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__, __Wildcard__> MallNamespace<__Table__>
for PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>> {
    type Delegate = GreetBye;
}
impl<__Table__> MallNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__, __Wildcard__> MallNamespace<__Table__>
for PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>> {
    type Delegate = GreetHello;
}
macro_rules! register_twice {
    ($($key:ident)*) => {
        cgp_namespace! { ShopNamespace { $(@ shop.$key : GreetHello,)* } }
    };
}
impl<__Table__, __Wildcard__> ShopNamespace<__Table__>
for PathCons<Symbol!("shop"), PathCons<Symbol!("two"), __Wildcard__>> {
    type Delegate = GreetHello;
}
impl<__Table__, __Wildcard__> ShopNamespace<__Table__>
for PathCons<Symbol!("shop"), PathCons<Symbol!("one"), __Wildcard__>> {
    type Delegate = GreetHello;
}
impl<__Table__, __Wildcard__> ShopNamespace<__Table__>
for PathCons<Symbol!("shop"), PathCons<Symbol!("one"), __Wildcard__>> {
    type Delegate = GreetHello;
}
fn main() {}
