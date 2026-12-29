#![feature(prelude_import)]
//! One of two namespaces that inherit from each other wires a component.
//!
//! The entry conflicts with the inheritance impl of its own namespace, because the compiler cannot
//! rule out that the parent has the key: that question leads back to the namespace itself. The
//! headline says that `NamespaceB` already covers the component, although no namespace but
//! `NamespaceA` names it, and nothing names the cycle.
//!
//! CGP error class: namespace inheritance cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-inheritance-cycle.md).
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
///Wiring table for the `NamespaceA` namespace.
pub struct __NamespaceAComponents;
///The `NamespaceA` namespace's wiring table.
pub trait NamespaceA<__Table__> {
    ///The provider table the `NamespaceA` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> NamespaceA<__Table__> for __Key__
where
    __Key__: NamespaceB<__NamespaceAComponents>,
    __Key__: NamespaceB<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__> NamespaceA<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
///Wiring table for the `NamespaceB` namespace.
pub struct __NamespaceBComponents;
///The `NamespaceB` namespace's wiring table.
pub trait NamespaceB<__Table__> {
    ///The provider table the `NamespaceB` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> NamespaceB<__Table__> for __Key__
where
    __Key__: NamespaceA<__NamespaceBComponents>,
    __Key__: NamespaceA<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
fn main() {}
