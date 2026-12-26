#![feature(prelude_import)]
//! Entries and registrations with an unused parameter that one macro of the program writes in
//! several calls.
//!
//! The impls of two calls declare their parameter at one place, and the tool takes the first of
//! them. The `[CGP-E019]` on `Kiosk` and the `[CGP-E018]` on `String` stand for both calls, and the
//! reports on `Mall` and `u8` show once those are fixed.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::fmt::Display;
use cgp::prelude::*;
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
pub struct ShowWith<T>(pub T);
macro_rules! wire {
    ($context:ident) => {
        delegate_components! { $context { < T > ShowImplComponent : ShowWith < T >, } }
    };
}
pub struct Kiosk;
pub struct Mall;
impl<T> DelegateComponent<ShowImplComponent> for Kiosk {
    type Delegate = ShowWith<T>;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowImplComponent, __Context__, __Params__> for Kiosk
where
    ShowWith<T>: IsProviderFor<ShowImplComponent, __Context__, __Params__>,
{}
impl<T> DelegateComponent<ShowImplComponent> for Mall {
    type Delegate = ShowWith<T>;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowImplComponent, __Context__, __Params__> for Mall
where
    ShowWith<T>: IsProviderFor<ShowImplComponent, __Context__, __Params__>,
{}
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
macro_rules! register {
    ($provider:ident, $key:ty) => {
        #[cgp_impl(new $provider)] #[default_impl($key in AppNamespace)] impl < T :
        Display > ShowImpl < T > { fn show(& self, value : & T) -> String { value
        .to_string() } }
    };
}
impl<__Context__, T: Display> ShowImpl<__Context__, T> for ShowText {
    fn show(__context__: &__Context__, value: &T) -> String {
        value.to_string()
    }
}
impl<__Context__, T: Display> IsProviderFor<ShowImplComponent, __Context__, (T)>
for ShowText {}
///Provider `ShowText` for [`ShowImpl`].
pub struct ShowText;
impl<T: Display, __Components__> AppNamespace<__Components__> for String {
    type Delegate = ShowText;
}
impl<__Context__, T: Display> ShowImpl<__Context__, T> for ShowNumber {
    fn show(__context__: &__Context__, value: &T) -> String {
        value.to_string()
    }
}
impl<__Context__, T: Display> IsProviderFor<ShowImplComponent, __Context__, (T)>
for ShowNumber {}
///Provider `ShowNumber` for [`ShowImpl`].
pub struct ShowNumber;
impl<T: Display, __Components__> AppNamespace<__Components__> for u8 {
    type Delegate = ShowNumber;
}
fn main() {}
