#![feature(prelude_import)]
//! Entries and a registration for a key that is a generic type, which leaves another parameter out.
//!
//! The key `Wrap<T>` uses `T` and not `U`. Each entry gets its `[CGP-E019]` and the registration
//! its `[CGP-E018]`, which name the key with its parameter.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::fmt::Display;
use cgp::prelude::*;
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: ShowImpl<__Context__, Value>,
{
    fn show(&self, value: &Value) -> String {
        <__Context__ as ShowImpl<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowImplComponent`], beside it.
pub trait ShowImpl<
    __Context__,
    Value,
>: IsProviderFor<ShowImplComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: &Value) -> String;
}
impl<__Provider__, __Context__, Value> ShowImpl<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowImplComponent>
        + IsProviderFor<ShowImplComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowImplComponent,
    >>::Delegate: ShowImpl<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Provider__ as DelegateComponent<
            ShowImplComponent,
        >>::Delegate as ShowImpl<__Context__, Value>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowImplComponent;
impl<__Context__, Value> ShowImpl<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <__Context__ as CanShow<Value>>::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowImplComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanShow<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> ShowImpl<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: ShowImpl<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as ShowImpl<__Context__, Value>>::show(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<ShowImplComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowImplComponent, __Context__, (Value)>
        + ShowImpl<__Context__, Value>,
{}
pub struct ShowWith<U>(pub U);
pub struct Wrap<T>(pub T);
pub struct App;
impl<T, U> DelegateComponent<Wrap<T>> for App {
    type Delegate = ShowWith<U>;
}
impl<
    T,
    U,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<Wrap<T>, __Context__, __Params__> for App
where
    ShowWith<U>: IsProviderFor<Wrap<T>, __Context__, __Params__>,
{}
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__, T, U> AppNamespace<__Table__> for Wrap<T> {
    type Delegate = ShowWith<U>;
}
///Wiring table for the `Defaults` namespace.
pub struct __DefaultsComponents;
///The `Defaults` namespace's wiring table.
pub trait Defaults<__Table__> {
    ///The provider table the `Defaults` namespace delegates to.
    type Delegate;
}
impl<__Context__, T: Display, U: From<T>> ShowImpl<__Context__, (T, U)> for ShowText {
    fn show(__context__: &__Context__, value: &(T, U)) -> String {
        value.0.to_string()
    }
}
impl<
    __Context__,
    T: Display,
    U: From<T>,
> IsProviderFor<ShowImplComponent, __Context__, ((T, U))> for ShowText {}
///Provider `ShowText` for [`ShowImpl`].
pub struct ShowText;
impl<T: Display, U: From<T>, __Components__> Defaults<__Components__> for Wrap<T> {
    type Delegate = ShowText;
}
fn main() {}
