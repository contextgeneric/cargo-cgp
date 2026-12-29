#![feature(prelude_import)]
//! A provider's table that takes its entries from a loop over registered types, checked for a type
//! that nothing registers.
//!
//! `ShowDefaults` loops over the types that providers register with `#[default_impl]`, and
//! `ShowListed` over a namespace of the program. `ShowJoined` joins a namespace that holds the
//! loop. `Item` is registered in none of them, so each table lacks an entry for it. The program
//! never wrote a bound on `DefaultImpls1` or on `ListedTypes`, which the loops bring in.
//!
//! `AppWithLoop` has the loop in its own table, so there the context itself lacks the wiring.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T) -> u8;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) -> u8 {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> u8;
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
    fn show(__context__: &__Context__, value: &T) -> u8 {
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
impl<__Context__> Shower<__Context__, u8> for ShowU8 {
    fn show(__context__: &__Context__, value: &u8) -> u8 {
        *value
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowU8 {}
///Provider `ShowU8` for [`Shower`].
pub struct ShowU8;
impl<__Components__> DefaultImpls1<ShowerComponent, __Components__> for u8 {
    type Delegate = ShowU8;
}
pub struct Item;
pub struct ShowDefaults;
impl DelegateComponent<ShowerComponent> for ShowDefaults {
    type Delegate = RedirectLookup<ShowDefaults, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for ShowDefaults
where
    RedirectLookup<
        ShowDefaults,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<ShowerComponent, PathCons<T, __Wildcard__>>>
for ShowDefaults
where
    T: DefaultImpls1<ShowerComponent, ShowDefaults, Delegate = Provider>,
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
    PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
    __Context__,
    __Params__,
> for ShowDefaults
where
    T: DefaultImpls1<ShowerComponent, ShowDefaults, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
///Wiring table for the `ListedTypes` namespace.
pub struct __ListedTypesComponents;
///The `ListedTypes` namespace's wiring table.
pub trait ListedTypes<__Table__> {
    ///The provider table the `ListedTypes` namespace delegates to.
    type Delegate;
}
impl<__Table__> ListedTypes<__Table__> for u8 {
    type Delegate = ShowU8;
}
pub struct ShowListed;
impl DelegateComponent<ShowerComponent> for ShowListed {
    type Delegate = RedirectLookup<ShowListed, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for ShowListed
where
    RedirectLookup<
        ShowListed,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<ShowerComponent, PathCons<T, __Wildcard__>>> for ShowListed
where
    T: ListedTypes<ShowListed, Delegate = Provider>,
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
    PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
    __Context__,
    __Params__,
> for ShowListed
where
    T: ListedTypes<ShowListed, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
///Wiring table for the `ShowNamespace` namespace.
pub struct __ShowNamespaceComponents;
///The `ShowNamespace` namespace's wiring table.
pub trait ShowNamespace<__Table__> {
    ///The provider table the `ShowNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> ShowNamespace<__Table__> for ShowerComponent {
    type Delegate = RedirectLookup<__Table__, Path!(@ShowerComponent)>;
}
impl<__Table__, __Wildcard__, T, Provider> ShowNamespace<__Table__>
for PathCons<ShowerComponent, PathCons<T, __Wildcard__>>
where
    T: DefaultImpls1<ShowerComponent, __Table__, Delegate = Provider>,
{
    type Delegate = Provider;
}
pub struct ShowJoined;
impl<__Key__, __Value__> DelegateComponent<__Key__> for ShowJoined
where
    __Key__: ShowNamespace<ShowJoined, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for ShowJoined
where
    __Key__: ShowNamespace<ShowJoined, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
pub struct AppWithDefaults;
impl DelegateComponent<ShowerComponent> for AppWithDefaults {
    type Delegate = ShowDefaults;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppWithDefaults
where
    ShowDefaults: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub struct AppWithList;
impl DelegateComponent<ShowerComponent> for AppWithList {
    type Delegate = ShowListed;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppWithList
where
    ShowListed: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub struct AppWithJoin;
impl DelegateComponent<ShowerComponent> for AppWithJoin {
    type Delegate = ShowJoined;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppWithJoin
where
    ShowJoined: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub struct AppWithLoop;
impl DelegateComponent<ShowerComponent> for AppWithLoop {
    type Delegate = RedirectLookup<AppWithLoop, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppWithLoop
where
    RedirectLookup<
        AppWithLoop,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<ShowerComponent, PathCons<T, __Wildcard__>>> for AppWithLoop
where
    T: DefaultImpls1<ShowerComponent, AppWithLoop, Delegate = Provider>,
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
    PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
    __Context__,
    __Params__,
> for AppWithLoop
where
    T: DefaultImpls1<ShowerComponent, AppWithLoop, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<ShowerComponent, PathCons<T, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckAppWithDefaults<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppWithDefaults<ShowerComponent, u8> for AppWithDefaults {}
impl __CheckAppWithDefaults<ShowerComponent, Item> for AppWithDefaults {}
trait __CheckAppWithList<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppWithList<ShowerComponent, u8> for AppWithList {}
impl __CheckAppWithList<ShowerComponent, Item> for AppWithList {}
trait __CheckAppWithJoin<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppWithJoin<ShowerComponent, u8> for AppWithJoin {}
impl __CheckAppWithJoin<ShowerComponent, Item> for AppWithJoin {}
trait __CheckAppWithLoop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppWithLoop<ShowerComponent, u8> for AppWithLoop {}
impl __CheckAppWithLoop<ShowerComponent, Item> for AppWithLoop {}
fn main() {}
