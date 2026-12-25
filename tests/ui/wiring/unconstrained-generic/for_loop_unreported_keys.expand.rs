#![feature(prelude_import)]
//! Two `for` loops whose keys do not use the loop's variable, and that `[CGP-E017]` cannot report.
//!
//! `App`'s loop is keyed by `Wrap<U>`, a type with an open parameter, which has no wording as a
//! key. `Child`'s loop is in a `cgp_namespace!` body, and the code describes a loop in a context's
//! wiring. An entry of a loop is no entry with generic parameters of its own, so `[CGP-E019]`
//! declines them too, and rustc's `E0207`s stay.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct First;
pub struct Wrap<T>(pub T);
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
impl<__Table__> TableA<__Table__> for String {
    type Delegate = First;
}
impl<__Table__> TableA<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
pub struct App;
impl<U, T, Provider> DelegateComponent<Wrap<U>> for App
where
    T: TableA<App, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    U,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<Wrap<U>, __Context__, __Params__> for App
where
    T: TableA<App, Delegate = Provider>,
    Provider: IsProviderFor<Wrap<U>, __Context__, __Params__>,
{}
///Wiring table for the `Child` namespace.
pub struct __ChildComponents;
///The `Child` namespace's wiring table.
pub trait Child<__Table__> {
    ///The provider table the `Child` namespace delegates to.
    type Delegate;
}
impl<__Table__, T, Provider> Child<__Table__> for GreeterComponent
where
    T: TableA<__Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
fn main() {}
