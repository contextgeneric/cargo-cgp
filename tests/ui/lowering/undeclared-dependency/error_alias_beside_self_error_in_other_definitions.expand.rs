#![feature(prelude_import)]
//! Definitions that write one unimported abstract type both as `Error` and as `Self::Error`.
//!
//! No requirement names the type here, apart from the last provider's. The two forms stand in the
//! signature and the body of a `#[cgp_fn]`, in a provider's method, header, and `where` clause, in
//! a component, and in a getter trait. One import on each definition fixes both forms, so the tool
//! reports each definition once, as a `[CGP-E035]` at `Self::Error`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `load_text` operation.
pub trait LoadText {
    ///The `load_text` operation.
    fn load_text(&self) -> Result<String, Error>;
}
impl<__Context__> LoadText for __Context__ {
    fn load_text(&self) -> Result<String, Error> {
        let _error: Option<Self::Error> = None;
        Ok(String::new())
    }
}
///The trait for the `load_more` operation.
pub trait LoadMore {
    ///The `load_more` operation.
    fn load_more(&self) -> Result<String, Self::Error>;
}
impl<__Context__> LoadMore for __Context__ {
    fn load_more(&self) -> Result<String, Self::Error> {
        let _error: Option<Error> = None;
        Ok(String::new())
    }
}
pub trait CanCheck<T> {
    fn check(&self, value: &T) -> bool;
}
impl<__Context__, T> CanCheck<T> for __Context__
where
    __Context__: Checker<__Context__, T>,
{
    fn check(&self, value: &T) -> bool {
        <__Context__ as Checker<__Context__, T>>::check(self, value)
    }
}
///Provider trait for [`CanCheck`]. A provider imports this trait's component key, [`CheckerComponent`], beside it.
pub trait Checker<__Context__, T>: IsProviderFor<CheckerComponent, __Context__, (T)> {
    fn check(__context__: &__Context__, value: &T) -> bool;
}
impl<__Provider__, __Context__, T> Checker<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<CheckerComponent>
        + IsProviderFor<CheckerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        CheckerComponent,
    >>::Delegate: Checker<__Context__, T>,
{
    fn check(__context__: &__Context__, value: &T) -> bool {
        <<__Provider__ as DelegateComponent<
            CheckerComponent,
        >>::Delegate as Checker<__Context__, T>>::check(__context__, value)
    }
}
///Component marker for [`CanCheck`].
pub struct CheckerComponent;
impl<__Context__, T> Checker<__Context__, T> for UseContext
where
    __Context__: CanCheck<T>,
{
    fn check(__context__: &__Context__, value: &T) -> bool {
        <__Context__ as CanCheck<T>>::check(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<CheckerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanCheck<T>,
{}
impl<__Context__, T, __Components__, __Path__> Checker<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Checker<__Context__, T>,
{
    fn check(__context__: &__Context__, value: &T) -> bool {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Checker<__Context__, T>>::check(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<CheckerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<CheckerComponent, __Context__, (T)>
        + Checker<__Context__, T>,
{}
impl<__Context__> Checker<__Context__, u8> for CheckInMethod {
    fn check(__context__: &__Context__, _value: &u8) -> bool {
        let _first: Option<__Context__::Error> = None;
        let _second: Option<Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, (u8)> for CheckInMethod {}
///Provider `CheckInMethod` for [`Checker`].
pub struct CheckInMethod;
impl<__Context__> Checker<__Context__, Error> for CheckInHeader {
    fn check(__context__: &__Context__, _value: &__Context__::Error) -> bool {
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, (Error)>
for CheckInHeader {}
///Provider `CheckInHeader` for [`Checker`].
pub struct CheckInHeader;
impl<__Context__, P> Checker<__Context__, P> for CheckInBound<P>
where
    Error: Clone,
{
    fn check(__context__: &__Context__, _value: &P) -> bool {
        let _error: Option<__Context__::Error> = None;
        true
    }
}
impl<__Context__, P> IsProviderFor<CheckerComponent, __Context__, (P)>
for CheckInBound<P>
where
    Error: Clone,
{}
///Provider `CheckInBound` for [`Checker`].
pub struct CheckInBound<P>(pub ::core::marker::PhantomData<P>);
pub trait CanLoad {
    fn load(&self) -> Result<u8, Error>;
    fn last_error(&self) -> Self::Error;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: Loader<__Context__>,
{
    fn load(&self) -> Result<u8, Error> {
        <__Context__ as Loader<__Context__>>::load(self)
    }
    fn last_error(&self) -> Self::Error {
        <__Context__ as Loader<__Context__>>::last_error(self)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()> {
    fn load(__context__: &__Context__) -> Result<u8, Error>;
    fn last_error(__context__: &__Context__) -> __Context__::Error;
}
impl<__Provider__, __Context__> Loader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<LoaderComponent>>::Delegate: Loader<__Context__>,
{
    fn load(__context__: &__Context__) -> Result<u8, Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__)
    }
    fn last_error(__context__: &__Context__) -> __Context__::Error {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::last_error(__context__)
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__> Loader<__Context__> for UseContext
where
    __Context__: CanLoad,
{
    fn load(__context__: &__Context__) -> Result<u8, Error> {
        <__Context__ as CanLoad>::load(__context__)
    }
    fn last_error(__context__: &__Context__) -> __Context__::Error {
        <__Context__ as CanLoad>::last_error(__context__)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for UseContext
where
    __Context__: CanLoad,
{}
impl<__Context__, __Components__, __Path__> Loader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Loader<__Context__>,
{
    fn load(__context__: &__Context__) -> Result<u8, Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__)
    }
    fn last_error(__context__: &__Context__) -> __Context__::Error {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::last_error(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LoaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LoaderComponent, __Context__, ()> + Loader<__Context__>,
{}
pub trait HasFailures {
    fn first_failure(&self) -> &Error;
    fn last_failure(&self) -> &Self::Error;
}
impl<__Context__> HasFailures for __Context__
where
    __Context__: HasField<Symbol!("first_failure"), Value = Error>,
    __Context__: HasField<Symbol!("last_failure"), Value = __Context__::Error>,
{
    fn first_failure(&self) -> &Error {
        HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("first_failure")>,
        )
    }
    fn last_failure(&self) -> &__Context__::Error {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("last_failure")>)
    }
}
pub trait CanSend<T>: HasErrorType {
    fn send(&self, value: &T) -> Result<u8, <Self as HasErrorType>::Error>;
}
impl<__Context__, T> CanSend<T> for __Context__
where
    __Context__: HasErrorType,
    __Context__: Sender<__Context__, T>,
{
    fn send(&self, value: &T) -> Result<u8, <Self as HasErrorType>::Error> {
        <__Context__ as Sender<__Context__, T>>::send(self, value)
    }
}
///Provider trait for [`CanSend`]. A provider imports this trait's component key, [`SenderComponent`], beside it.
pub trait Sender<__Context__, T>: IsProviderFor<SenderComponent, __Context__, (T)>
where
    __Context__: HasErrorType,
{
    fn send(
        __context__: &__Context__,
        value: &T,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__, T> Sender<__Context__, T> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<SenderComponent>
        + IsProviderFor<SenderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        SenderComponent,
    >>::Delegate: Sender<__Context__, T>,
{
    fn send(
        __context__: &__Context__,
        value: &T,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            SenderComponent,
        >>::Delegate as Sender<__Context__, T>>::send(__context__, value)
    }
}
///Component marker for [`CanSend`].
pub struct SenderComponent;
impl<__Context__, T> Sender<__Context__, T> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanSend<T>,
{
    fn send(
        __context__: &__Context__,
        value: &T,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanSend<T>>::send(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<SenderComponent, __Context__, (T)> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanSend<T>,
{}
impl<__Context__, T, __Components__, __Path__> Sender<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Sender<__Context__, T>,
{
    fn send(
        __context__: &__Context__,
        value: &T,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Sender<__Context__, T>>::send(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<SenderComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<SenderComponent, __Context__, (T)>
        + Sender<__Context__, T>,
{}
impl<__Context__> Sender<__Context__, __Context__::Error> for SendInHeader {
    fn send(__context__: &__Context__, _value: &Error) -> Result<u8, Error> {
        Ok(0)
    }
}
impl<__Context__> IsProviderFor<SenderComponent, __Context__, (__Context__::Error)>
for SendInHeader {}
///Provider `SendInHeader` for [`Sender`].
pub struct SendInHeader;
fn main() {}
