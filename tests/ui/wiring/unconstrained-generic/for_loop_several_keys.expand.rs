#![feature(prelude_import)]
//! `for` loops with several entries, some of whose keys skip the loop's variable.
//!
//! The entries of a loop share its variables, so the compiler's caret does not tell them apart. The
//! tool reads the first entry alone. In `Kiosk` that one skips `T`, and the `[CGP-E017]` names it.
//! In `Shop` that one uses `T`, so rustc's `E0207`s on the second entry stay. In `Mall` both skip
//! `T`, and the `[CGP-E017]` names the first.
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
pub struct Kiosk;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>> for Kiosk
where
    T: TableA<Kiosk, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>,
    __Context__,
    __Params__,
> for Kiosk
where
    T: TableA<Kiosk, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Right, PathCons<T, __Wildcard__>>>>
for Kiosk
where
    T: TableA<Kiosk, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Right, PathCons<T, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Kiosk
where
    T: TableA<Kiosk, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Right, PathCons<T, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Shop;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>>
for Shop
where
    T: TableA<Shop, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Shop
where
    T: TableA<Shop, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>> for Shop
where
    T: TableA<Shop, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>,
    __Context__,
    __Params__,
> for Shop
where
    T: TableA<Shop, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Mall;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>,
    __Context__,
    __Params__,
> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Left, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>,
    __Context__,
    __Params__,
> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
