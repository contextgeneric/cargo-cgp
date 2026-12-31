#![feature(prelude_import)]
//! Bare-key `for` loops in a `cgp_namespace!` body, whose entries each cover every key.
//!
//! `Repeated` loops over `TableA` twice, so one key is wired twice, `[CGP-E010]`, and the key is
//! every key forwarded through `TableA`. `Merged` loops over two tables, so the keys differ,
//! `[CGP-E011]`, and the later loop covers the keys of the earlier one. A context with two such
//! loops joins two namespaces instead, `[CGP-E012]`
//! ([for_loop_bare_key.rs](../namespace-forwarding-conflict/for_loop_bare_key.rs)).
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
///Wiring table for the `TableA` namespace.
pub struct __TableAComponents;
///The `TableA` namespace's wiring table.
pub trait TableA<__Table__> {
    ///The provider table the `TableA` namespace delegates to.
    type Delegate;
}
impl<__Table__> TableA<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
///Wiring table for the `TableB` namespace.
pub struct __TableBComponents;
///The `TableB` namespace's wiring table.
pub trait TableB<__Table__> {
    ///The provider table the `TableB` namespace delegates to.
    type Delegate;
}
impl<__Table__> TableB<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
///Wiring table for the `Repeated` namespace.
pub struct __RepeatedComponents;
///The `Repeated` namespace's wiring table.
pub trait Repeated<__Table__> {
    ///The provider table the `Repeated` namespace delegates to.
    type Delegate;
}
impl<__Table__, Key, Value> Repeated<__Table__> for Key
where
    Key: TableA<__Table__, Delegate = Value>,
{
    type Delegate = Value;
}
impl<__Table__, Key, Value> Repeated<__Table__> for Key
where
    Key: TableA<__Table__, Delegate = Value>,
{
    type Delegate = Value;
}
///Wiring table for the `Merged` namespace.
pub struct __MergedComponents;
///The `Merged` namespace's wiring table.
pub trait Merged<__Table__> {
    ///The provider table the `Merged` namespace delegates to.
    type Delegate;
}
impl<__Table__, Key, Value> Merged<__Table__> for Key
where
    Key: TableA<__Table__, Delegate = Value>,
{
    type Delegate = Value;
}
impl<__Table__, Key, Value> Merged<__Table__> for Key
where
    Key: TableB<__Table__, Delegate = Value>,
{
    type Delegate = Value;
}
fn main() {}
