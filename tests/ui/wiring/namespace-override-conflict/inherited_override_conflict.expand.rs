#![feature(prelude_import)]
//! A child namespace that inherits a parent and then
//! *redefines* a key the parent already binds: a namespace entry cannot be
//! overridden by an inheriting namespace.
//!
//! `new ChildNs: BaseNs` emits the inheritance blanket impl `impl<Table, Key,
//! Value> ChildNs<Table> for Key where Key: BaseNs<__ChildNsComponents>, Key:
//! BaseNs<Table, Delegate = Value>`, which forwards *every* key `BaseNs` resolves,
//! including `GreeterComponent`, since `BaseNs` binds it. The child's own
//! `GreeterComponent: GreetBye` entry emits a second impl `impl<Table> ChildNs<Table>
//! for GreeterComponent`, and the two overlap for that key, so coherence rejects the
//! pair (`E0119`, a *single* conflict on `ChildNs<_> for GreeterComponent`, since a
//! namespace emits only its own lookup-trait impl, not the context-side
//! `DelegateComponent`/`IsProviderFor` pair). Inheritance layers new keys onto a
//! parent; it cannot revise the parent's existing keys. To vary a key per
//! configuration, leave it *unbound* in the shared base and bind it in each child,
//! rather than binding it in the base and overriding it. CGP lowers both impls
//! faithfully; only the whole program reveals the overlap, so it defers to the
//! compiler.
//!
//! This is the namespace-level (inheritance) shape of the override-conflict class;
//! contrast the context-level shape in override_registered_path.rs, where a context
//! joining a namespace tries to override a path the namespace registers.
//!
//! The tool recognizes the shape by the namespace-trait impls at the two carets and rewrites the
//! header to `[CGP-E011]`, naming the key the child binds and the parent that already sets it. The
//! parent binds `GreeterComponent` to a provider rather than to a redirect, which separates this
//! from namespace_inherited_unprefixed_key.rs: there the parent's value normalizes to a
//! `RedirectLookup`, so the collision reads as `[CGP-E013]` and names the path to write instead.
//!
//! See cgp-knowledge-base/cgp/errors/wiring/namespace-override-conflict.md and
//! cgp-knowledge-base/cargo-cgp/error-code.md (CGP-E011).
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
        "Hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Greeter<__Context__> for GreetBye {
    fn greet(__context__: &__Context__) -> String {
        "Bye".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBye {}
///Provider `GreetBye` for [`Greeter`].
pub struct GreetBye;
///Wiring table for the `BaseNs` namespace.
pub struct __BaseNsComponents;
///The `BaseNs` namespace's wiring table.
pub trait BaseNs<__Table__> {
    ///The provider table the `BaseNs` namespace delegates to.
    type Delegate;
}
impl<__Table__> BaseNs<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
///Wiring table for the `ChildNs` namespace.
pub struct __ChildNsComponents;
///The `ChildNs` namespace's wiring table.
pub trait ChildNs<__Table__> {
    ///The provider table the `ChildNs` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> ChildNs<__Table__> for __Key__
where
    __Key__: BaseNs<__ChildNsComponents>,
    __Key__: BaseNs<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__> ChildNs<__Table__> for GreeterComponent {
    type Delegate = GreetBye;
}
fn main() {}
