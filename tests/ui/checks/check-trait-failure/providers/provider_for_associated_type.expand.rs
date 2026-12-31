#![feature(prelude_import)]
//! Providers whose header takes an associated type, wired where another type is asked for.
//!
//! `ShowOwn` implements `Shower` for `<App as HasValue>::Value`, which is `String`, and `ShowAll`
//! for a list of them. The check asks each for another type. The output names both the type that
//! the header stands for and the one that is asked for. `ShowBeside` takes a `u8` beside the
//! `Value` of its own context, and the check asks for a `u16` there. Its header reads as the impl
//! writes it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasValue {
    type Value;
}
pub struct App;
impl HasValue for App {
    type Value = String;
}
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
impl<__Context__> Shower<__Context__, <App as HasValue>::Value> for ShowOwn {
    fn show(__context__: &__Context__, value: &<App as HasValue>::Value) -> String {
        value.clone()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (<App as HasValue>::Value)>
for ShowOwn {}
///Provider `ShowOwn` for [`Shower`].
pub struct ShowOwn;
impl<__Context__> Shower<__Context__, Vec<<App as HasValue>::Value>> for ShowAll {
    fn show(__context__: &__Context__, value: &Vec<<App as HasValue>::Value>) -> String {
        value.concat()
    }
}
impl<
    __Context__,
> IsProviderFor<ShowerComponent, __Context__, (Vec<<App as HasValue>::Value>)>
for ShowAll {}
///Provider `ShowAll` for [`Shower`].
pub struct ShowAll;
impl<__Context__> Shower<__Context__, (u8, __Context__::Value)> for ShowBeside
where
    __Context__: HasValue,
{
    fn show(__context__: &__Context__, _value: &(u8, __Context__::Value)) -> String {
        "a pair".to_owned()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, ((u8, __Context__::Value))>
for ShowBeside
where
    __Context__: HasValue,
{}
///Provider `ShowBeside` for [`Shower`].
pub struct ShowBeside;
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
> DelegateComponent<PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>> for App {
    type Delegate = ShowOwn;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowOwn: IsProviderFor<
        PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<String, __Wildcard__>>> for App {
    type Delegate = ShowOwn;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowOwn: IsProviderFor<
        PathCons<ShowerComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Vec<u8>, __Wildcard__>>> for App {
    type Delegate = ShowAll;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Vec<u8>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowAll: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Vec<u8>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<(u16, String), __Wildcard__>>>
for App {
    type Delegate = ShowBeside;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<(u16, String), __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowBeside: IsProviderFor<
        PathCons<ShowerComponent, PathCons<(u16, String), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<ShowerComponent, String> for App {}
impl __CheckApp<ShowerComponent, Vec<u8>> for App {}
impl __CheckApp<ShowerComponent, (u16, String)> for App {}
fn main() {}
