#![feature(prelude_import)]
//! `for` loops over namespaces without an entry for a component or a path.
//!
//! `EmptyTable` has no entry, `RenamedTable` comes from `cgp_namespace!` under another name,
//! `MadeTable` from a macro of the program, and `ChildTable` has a parent with an entry for a type
//! alone. The tool knows a namespace by its entries for a component or a path, so each loop gets
//! the `[CGP-E019]` of an entry, whose help says to remove the loop's variables.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::{cgp_namespace as table, *};
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: ShowImpl<__Context__, T>,
{
    fn show(&self, value: &T) -> String {
        __Context__::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowImplComponent`], beside it.
pub trait ShowImpl<__Context__, T>: IsProviderFor<ShowImplComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> ShowImpl<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowImplComponent>
        + IsProviderFor<ShowImplComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowImplComponent,
    >>::Delegate: ShowImpl<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <__Provider__ as DelegateComponent<
            ShowImplComponent,
        >>::Delegate::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowImplComponent;
impl<__Context__, T> ShowImpl<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        __Context__::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowImplComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> ShowImpl<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: ShowImpl<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) -> String {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowImplComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowImplComponent, __Context__, (T)>
        + ShowImpl<__Context__, T>,
{}
impl<__Context__> ShowImpl<__Context__, String> for ShowText {
    fn show(__context__: &__Context__, value: &String) -> String {
        value.clone()
    }
}
impl<__Context__> IsProviderFor<ShowImplComponent, __Context__, (String)> for ShowText {}
///Provider `ShowText` for [`ShowImpl`].
pub struct ShowText;
///Wiring table for the `EmptyTable` namespace.
pub struct __EmptyTableComponents;
///The `EmptyTable` namespace's wiring table.
pub trait EmptyTable<__Table__> {
    ///The provider table the `EmptyTable` namespace delegates to.
    type Delegate;
}
///Wiring table for the `RenamedTable` namespace.
pub struct __RenamedTableComponents;
///The `RenamedTable` namespace's wiring table.
pub trait RenamedTable<__Table__> {
    ///The provider table the `RenamedTable` namespace delegates to.
    type Delegate;
}
impl<__Table__> RenamedTable<__Table__> for String {
    type Delegate = ShowText;
}
macro_rules! make_table {
    ($name:ident) => {
        cgp_namespace! { new $name { String : ShowText, } }
    };
}
///Wiring table for the `MadeTable` namespace.
pub struct __MadeTableComponents;
///The `MadeTable` namespace's wiring table.
pub trait MadeTable<__Table__> {
    ///The provider table the `MadeTable` namespace delegates to.
    type Delegate;
}
impl<__Table__> MadeTable<__Table__> for String {
    type Delegate = ShowText;
}
///Wiring table for the `ChildTable` namespace.
pub struct __ChildTableComponents;
///The `ChildTable` namespace's wiring table.
pub trait ChildTable<__Table__> {
    ///The provider table the `ChildTable` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> ChildTable<__Table__> for __Key__
where
    __Key__: MadeTable<__ChildTableComponents>,
    __Key__: MadeTable<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
pub struct App;
pub struct Shop;
pub struct Kiosk;
pub struct Mall;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>>
for App
where
    T: EmptyTable<App, Delegate = Provider>,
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
    PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    T: EmptyTable<App, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>>
for Shop
where
    T: RenamedTable<Shop, Delegate = Provider>,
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
    PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Shop
where
    T: RenamedTable<Shop, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>>
for Kiosk
where
    T: MadeTable<Kiosk, Delegate = Provider>,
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
    PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Kiosk
where
    T: MadeTable<Kiosk, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>>
for Mall
where
    T: ChildTable<Mall, Delegate = Provider>,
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
    PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Mall
where
    T: ChildTable<Mall, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<ShowImplComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
