#![feature(prelude_import)]
//! `for` loops with a first key of another kind before a key that skips the loop's variable.
//!
//! In `App`, the first key skips `T` too, and is a generic type, which the `[CGP-E017]` names with
//! its own parameter. In `Shop`, a checked loop, the first key uses `T`. In `Mall`, the later key
//! has a parameter of its own, which is used beside the skipped `T`. The code names the later key
//! of both.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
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
pub struct Wrap<T>(pub T);
pub struct Left;
pub struct Right;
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
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>> for App
where
    T: TableA<App, Delegate = Provider>,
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
> for App
where
    T: TableA<App, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Right, __Wildcard__>>,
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
trait __CanUseShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
pub struct Mall;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>>
for Mall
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
    PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Left, PathCons<T, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    U,
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Right, PathCons<U, __Wildcard__>>>>
for Mall
where
    T: TableA<Mall, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    U,
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Right, PathCons<U, __Wildcard__>>>,
    __Context__,
    __Params__,
> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Right, PathCons<U, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
