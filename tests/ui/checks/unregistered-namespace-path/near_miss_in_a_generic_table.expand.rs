#![feature(prelude_import)]
//! Contexts that miss `@app.GreeterComponent`, where an entry over a parameter wires the near miss
//! `@App.GreeterComponent`.
//!
//! The entry of `<T> Store<T>` covers `Store<u8>`, that of `<T> Nested<Vec<T>>` covers
//! `Nested<Vec<u8>>`, and that of `<'a> View<'a>` covers `View<'static>`. Each block must have the
//! `help` on the similar key. `<T> Nested<Vec<T>>` does not cover `Nested<u8>`, whose block must
//! have only the `help` to wire the key.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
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
impl<__Components__> DefaultNamespace<__Components__> for GreeterComponent {
    type Delegate = RedirectLookup<__Components__, Path!(@app.GreeterComponent)>;
}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct App;
pub struct Store<T>(pub PhantomData<T>);
pub struct Nested<T>(pub PhantomData<T>);
pub struct View<'a>(pub &'a str);
impl<T, __Key__, __Value__> DelegateComponent<__Key__> for Store<T>
where
    __Key__: DefaultNamespace<Store<T>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    T,
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for Store<T>
where
    __Key__: DefaultNamespace<Store<T>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    T,
    __Wildcard__,
> DelegateComponent<PathCons<App, PathCons<GreeterComponent, __Wildcard__>>>
for Store<T> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Store<T>
where
    GreetHello: IsProviderFor<
        PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<T, __Key__, __Value__> DelegateComponent<__Key__> for Nested<Vec<T>>
where
    __Key__: DefaultNamespace<Nested<Vec<T>>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    T,
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for Nested<Vec<T>>
where
    __Key__: DefaultNamespace<Nested<Vec<T>>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    T,
    __Wildcard__,
> DelegateComponent<PathCons<App, PathCons<GreeterComponent, __Wildcard__>>>
for Nested<Vec<T>> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Nested<Vec<T>>
where
    GreetHello: IsProviderFor<
        PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<__Key__, __Value__> DelegateComponent<__Key__> for Nested<u8>
where
    __Key__: DefaultNamespace<Nested<u8>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for Nested<u8>
where
    __Key__: DefaultNamespace<Nested<u8>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<'a, __Key__, __Value__> DelegateComponent<__Key__> for View<'a>
where
    __Key__: DefaultNamespace<View<'a>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    'a,
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for View<'a>
where
    __Key__: DefaultNamespace<View<'a>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    'a,
    __Wildcard__,
> DelegateComponent<PathCons<App, PathCons<GreeterComponent, __Wildcard__>>>
for View<'a> {
    type Delegate = GreetHello;
}
impl<
    'a,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for View<'a>
where
    GreetHello: IsProviderFor<
        PathCons<App, PathCons<GreeterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait CheckStore<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckStore<GreeterComponent, ()> for Store<u8> {}
trait CheckNested<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckNested<GreeterComponent, ()> for Nested<Vec<u8>> {}
trait CheckOtherNested<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckOtherNested<GreeterComponent, ()> for Nested<u8> {}
trait CheckView<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckView<GreeterComponent, ()> for View<'static> {}
fn main() {}
