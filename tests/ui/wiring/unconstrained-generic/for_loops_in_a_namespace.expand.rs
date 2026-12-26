#![feature(prelude_import)]
//! `for` loops in `cgp_namespace!` bodies whose key skips the loop's variable.
//!
//! `[CGP-E017]` reads the loops in the wiring of a context alone, and `[CGP-E019]` leaves a loop's
//! own variable, so rustc's `E0207`s stay. The loop of `UsesVariable` uses its variable and is
//! right.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
        __Context__::greet(self)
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
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        __Context__::greet(__context__)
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
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
pub struct Left;
pub struct Right;
///Wiring table for the `ByComponent` namespace.
pub struct __ByComponentComponents;
///The `ByComponent` namespace's wiring table.
pub trait ByComponent<__Table__> {
    ///The provider table the `ByComponent` namespace delegates to.
    type Delegate;
}
impl<__Table__, T, Provider> ByComponent<__Table__> for GreeterComponent
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
///Wiring table for the `ByPath` namespace.
pub struct __ByPathComponents;
///The `ByPath` namespace's wiring table.
pub trait ByPath<__Table__> {
    ///The provider table the `ByPath` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> ByPath<__Table__> for __Key__
where
    __Key__: TableA<__ByPathComponents>,
    __Key__: TableA<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__, __Wildcard__, T, Provider> ByPath<__Table__>
for PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<__Table__, __Wildcard__, T, Provider> ByPath<__Table__>
for PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
///Wiring table for the `ByType` namespace.
pub struct __ByTypeComponents;
///The `ByType` namespace's wiring table.
pub trait ByType<__Table__> {
    ///The provider table the `ByType` namespace delegates to.
    type Delegate;
}
impl<__Table__, T, Provider> ByType<__Table__> for String
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
///Wiring table for the `UsesVariable` namespace.
pub struct __UsesVariableComponents;
///The `UsesVariable` namespace's wiring table.
pub trait UsesVariable<__Table__> {
    ///The provider table the `UsesVariable` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Wildcard__, T, Provider> UsesVariable<__Table__>
for PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
fn main() {}
