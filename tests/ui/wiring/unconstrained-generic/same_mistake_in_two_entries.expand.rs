#![feature(prelude_import)]
//! The same mistake in the entries of two contexts that have one name.
//!
//! `first::App` and `second::App` each have an entry whose key skips its parameter (`[CGP-E019]`),
//! and a `for` loop whose key skips its variable (`[CGP-E017]`). The errors of the two contexts
//! read alike, and each entry gets its own. The compiler reports a parameter once for each impl of
//! its entry, and the two variables of a loop apart, which leaves one report for each entry.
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
impl<__Context__, T> Greeter<__Context__> for GreetWith<T> {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<GreeterComponent, __Context__, ()> for GreetWith<T> {}
///Provider `GreetWith` for [`Greeter`].
pub struct GreetWith<T>(pub ::core::marker::PhantomData<T>);
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) -> String {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> Shower<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
impl<__Context__, T> Shower<__Context__, T> for ShowNothing {
    fn show(__context__: &__Context__, _value: &T) -> String {
        String::new()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNothing {}
///Provider `ShowNothing` for [`Shower`].
pub struct ShowNothing;
///Wiring table for the `Units` namespace.
pub struct __UnitsComponents;
///The `Units` namespace's wiring table.
pub trait Units<__Table__> {
    ///The provider table the `Units` namespace delegates to.
    type Delegate;
}
impl<__Table__> Units<__Table__> for u8 {
    type Delegate = ShowNothing;
}
mod first {
    use super::*;
    pub struct App;
    impl DelegateComponent<ShowerComponent> for App {
        type Delegate = RedirectLookup<App, Path!(@ShowerComponent)>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for App
    where
        RedirectLookup<
            App,
            Path!(@ShowerComponent),
        >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    impl<
        __Wildcard__,
        T,
        Provider,
    > DelegateComponent<PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>> for App
    where
        T: Units<App, Delegate = Provider>,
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
        PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    > for App
    where
        T: Units<App, Delegate = Provider>,
        Provider: IsProviderFor<
            PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
            __Context__,
            __Params__,
        >,
    {}
    impl<T> DelegateComponent<GreeterComponent> for App {
        type Delegate = GreetWith<T>;
    }
    impl<
        T,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for App
    where
        GreetWith<T>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
    {}
}
mod second {
    use super::*;
    pub struct App;
    impl DelegateComponent<ShowerComponent> for App {
        type Delegate = RedirectLookup<App, Path!(@ShowerComponent)>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for App
    where
        RedirectLookup<
            App,
            Path!(@ShowerComponent),
        >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    impl<
        __Wildcard__,
        T,
        Provider,
    > DelegateComponent<PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>> for App
    where
        T: Units<App, Delegate = Provider>,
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
        PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    > for App
    where
        T: Units<App, Delegate = Provider>,
        Provider: IsProviderFor<
            PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
            __Context__,
            __Params__,
        >,
    {}
    impl<T> DelegateComponent<GreeterComponent> for App {
        type Delegate = GreetWith<T>;
    }
    impl<
        T,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for App
    where
        GreetWith<T>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
    {}
}
fn main() {}
