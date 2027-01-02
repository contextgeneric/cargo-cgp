#![feature(prelude_import)]
//! A context joins one of two namespaces that inherit from each other, and is checked.
//!
//! The pinned nightly accepts the two definitions, as `namespace_inheritance_cycle.rs` shows. The
//! check then fails, since the lookup of the component goes around the two namespaces without an
//! end. The headline is right, but nothing names the namespaces. The help asks for another
//! provider, while the context names none, and the fix is to remove one of the two parents.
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
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: NamespaceA<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: NamespaceA<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
