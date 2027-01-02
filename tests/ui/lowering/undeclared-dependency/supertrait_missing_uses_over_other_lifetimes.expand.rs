#![feature(prelude_import)]
//! Requirements over every lifetime, in providers that need the same trait for other lifetimes too.
//!
//! `#[uses(for<'b> CanBorrow<'b>)]` declares the trait for `'static`, for a lifetime of the
//! provider, and for a `for<'c>` under another name. A declaration of `CanFail` brings along its
//! supertrait `HasErrorType`. rustc reports each need by itself, and one `[CGP-E036]` for each
//! provider stands for all of its errors. `CanLend` holds for each type with `CanBorrow`, and its
//! requirement is reported as `CanLend` all the same.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanBorrow<'a> {}
pub trait CanLend<'a> {}
impl<'a, T: CanBorrow<'a>> CanLend<'a> for T {}
pub trait CanFail<'a>: HasErrorType {}
pub trait CanPair<'a, 'b> {}
pub struct Once<T: CanBorrow<'static>>(pub T);
pub struct Always<T: for<'c> CanBorrow<'c>>(pub T);
pub struct Paired<'a, T: for<'c> CanPair<'c, 'a>>(pub &'a u8, pub T);
pub trait CanGreet<'a, T>: for<'b> CanBorrow<'b> {
    type Output;
    fn greet(&self, value: &'a T);
}
impl<'a, __Context__, T> CanGreet<'a, T> for __Context__
where
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: Greeter<'a, __Context__, T>,
{
    type Output = <__Context__ as Greeter<'a, __Context__, T>>::Output;
    fn greet(&self, value: &'a T) {
        <__Context__ as Greeter<'a, __Context__, T>>::greet(self, value)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<
    'a,
    __Context__,
    T,
>: IsProviderFor<GreeterComponent, __Context__, (Life<'a>, T)>
where
    __Context__: for<'b> CanBorrow<'b>,
{
    type Output;
    fn greet(__context__: &__Context__, value: &'a T);
}
impl<'a, __Provider__, __Context__, T> Greeter<'a, __Context__, T> for __Provider__
where
    __Context__: for<'b> CanBorrow<'b>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, (Life<'a>, T)>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<'a, __Context__, T>,
{
    type Output = <<__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate as Greeter<'a, __Context__, T>>::Output;
    fn greet(__context__: &__Context__, value: &'a T) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<'a, __Context__, T>>::greet(__context__, value)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<'a, __Context__, T> Greeter<'a, __Context__, T> for UseContext
where
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: CanGreet<'a, T>,
{
    type Output = <__Context__ as CanGreet<'a, T>>::Output;
    fn greet(__context__: &__Context__, value: &'a T) {
        <__Context__ as CanGreet<'a, T>>::greet(__context__, value)
    }
}
impl<'a, __Context__, T> IsProviderFor<GreeterComponent, __Context__, (Life<'a>, T)>
for UseContext
where
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: CanGreet<'a, T>,
{}
impl<'a, __Context__, T, __Components__, __Path__> Greeter<'a, __Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanBorrow<'b>,
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Greeter<'a, __Context__, T>,
{
    type Output = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate as Greeter<'a, __Context__, T>>::Output;
    fn greet(__context__: &__Context__, value: &'a T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Greeter<'a, __Context__, T>>::greet(__context__, value)
    }
}
impl<
    'a,
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, (Life<'a>, T)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanBorrow<'b>,
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Greeter<'a, __Context__, T>,
{}
impl<'text, __Context__, T> Greeter<'text, __Context__, T> for GreetOnce {
    type Output = Option<Once<__Context__>>;
    fn greet(__context__: &__Context__, _value: &'text T) {}
}
impl<
    'text,
    __Context__,
    T,
> IsProviderFor<GreeterComponent, __Context__, (Life<'text>, T)> for GreetOnce {}
///Provider `GreetOnce` for [`Greeter`].
pub struct GreetOnce;
impl<'text, __Context__, Item, T> Greeter<'text, __Context__, T> for GreetAlways<Item> {
    type Output = Option<Always<__Context__>>;
    fn greet(__context__: &__Context__, _value: &'text T) {
        let _once: Option<Once<__Context__>> = None;
    }
}
impl<
    'text,
    __Context__,
    Item,
    T,
> IsProviderFor<GreeterComponent, __Context__, (Life<'text>, T)> for GreetAlways<Item> {}
///Provider `GreetAlways` for [`Greeter`].
pub struct GreetAlways<Item>(pub ::core::marker::PhantomData<Item>);
pub trait CanJoin<'a>: for<'x, 'y> CanPair<'x, 'y> {
    fn join(&self, text: &'a str);
}
impl<'a, __Context__> CanJoin<'a> for __Context__
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Context__: Pairer<'a, __Context__>,
{
    fn join(&self, text: &'a str) {
        <__Context__ as Pairer<'a, __Context__>>::join(self, text)
    }
}
///Provider trait for [`CanJoin`]. A provider imports this trait's component key, [`PairerComponent`], beside it.
pub trait Pairer<
    'a,
    __Context__,
>: IsProviderFor<PairerComponent, __Context__, (Life<'a>)>
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
{
    fn join(__context__: &__Context__, text: &'a str);
}
impl<'a, __Provider__, __Context__> Pairer<'a, __Context__> for __Provider__
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Provider__: DelegateComponent<PairerComponent>
        + IsProviderFor<PairerComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        PairerComponent,
    >>::Delegate: Pairer<'a, __Context__>,
{
    fn join(__context__: &__Context__, text: &'a str) {
        <<__Provider__ as DelegateComponent<
            PairerComponent,
        >>::Delegate as Pairer<'a, __Context__>>::join(__context__, text)
    }
}
///Component marker for [`CanJoin`].
pub struct PairerComponent;
impl<'a, __Context__> Pairer<'a, __Context__> for UseContext
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Context__: CanJoin<'a>,
{
    fn join(__context__: &__Context__, text: &'a str) {
        <__Context__ as CanJoin<'a>>::join(__context__, text)
    }
}
impl<'a, __Context__> IsProviderFor<PairerComponent, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Context__: CanJoin<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Pairer<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Pairer<'a, __Context__>,
{
    fn join(__context__: &__Context__, text: &'a str) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Pairer<'a, __Context__>>::join(__context__, text)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PairerComponent, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'x, 'y> CanPair<'x, 'y>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Pairer<'a, __Context__>,
{}
impl<'text, __Context__> Pairer<'text, __Context__> for JoinWithin {
    fn join(__context__: &__Context__, _text: &'text str) {
        let _paired: Option<Paired<'static, __Context__>> = None;
    }
}
impl<'text, __Context__> IsProviderFor<PairerComponent, __Context__, (Life<'text>)>
for JoinWithin {}
///Provider `JoinWithin` for [`Pairer`].
pub struct JoinWithin;
pub trait CanStop: for<'b> CanFail<'b> {
    fn stop(&self);
}
impl<__Context__> CanStop for __Context__
where
    __Context__: for<'b> CanFail<'b>,
    __Context__: Failer<__Context__>,
{
    fn stop(&self) {
        <__Context__ as Failer<__Context__>>::stop(self)
    }
}
///Provider trait for [`CanStop`]. A provider imports this trait's component key, [`FailerComponent`], beside it.
pub trait Failer<__Context__>: IsProviderFor<FailerComponent, __Context__, ()>
where
    __Context__: for<'b> CanFail<'b>,
{
    fn stop(__context__: &__Context__);
}
impl<__Provider__, __Context__> Failer<__Context__> for __Provider__
where
    __Context__: for<'b> CanFail<'b>,
    __Provider__: DelegateComponent<FailerComponent>
        + IsProviderFor<FailerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<FailerComponent>>::Delegate: Failer<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FailerComponent,
        >>::Delegate as Failer<__Context__>>::stop(__context__)
    }
}
///Component marker for [`CanStop`].
pub struct FailerComponent;
impl<__Context__> Failer<__Context__> for UseContext
where
    __Context__: for<'b> CanFail<'b>,
    __Context__: CanStop,
{
    fn stop(__context__: &__Context__) {
        <__Context__ as CanStop>::stop(__context__)
    }
}
impl<__Context__> IsProviderFor<FailerComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> CanFail<'b>,
    __Context__: CanStop,
{}
impl<__Context__, __Components__, __Path__> Failer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanFail<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Failer<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Failer<__Context__>>::stop(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FailerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanFail<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FailerComponent, __Context__, ()> + Failer<__Context__>,
{}
impl<__Context__> Failer<__Context__> for StopOnError {
    fn stop(__context__: &__Context__) {
        let _error: Option<<__Context__ as HasErrorType>::Error> = None;
    }
}
impl<__Context__> IsProviderFor<FailerComponent, __Context__, ()> for StopOnError {}
///Provider `StopOnError` for [`Failer`].
pub struct StopOnError;
pub trait CanOffer: for<'b> CanLend<'b> {
    fn offer(&self);
}
impl<__Context__> CanOffer for __Context__
where
    __Context__: for<'b> CanLend<'b>,
    __Context__: Lender<__Context__>,
{
    fn offer(&self) {
        <__Context__ as Lender<__Context__>>::offer(self)
    }
}
///Provider trait for [`CanOffer`]. A provider imports this trait's component key, [`LenderComponent`], beside it.
pub trait Lender<__Context__>: IsProviderFor<LenderComponent, __Context__, ()>
where
    __Context__: for<'b> CanLend<'b>,
{
    fn offer(__context__: &__Context__);
}
impl<__Provider__, __Context__> Lender<__Context__> for __Provider__
where
    __Context__: for<'b> CanLend<'b>,
    __Provider__: DelegateComponent<LenderComponent>
        + IsProviderFor<LenderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<LenderComponent>>::Delegate: Lender<__Context__>,
{
    fn offer(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            LenderComponent,
        >>::Delegate as Lender<__Context__>>::offer(__context__)
    }
}
///Component marker for [`CanOffer`].
pub struct LenderComponent;
impl<__Context__> Lender<__Context__> for UseContext
where
    __Context__: for<'b> CanLend<'b>,
    __Context__: CanOffer,
{
    fn offer(__context__: &__Context__) {
        <__Context__ as CanOffer>::offer(__context__)
    }
}
impl<__Context__> IsProviderFor<LenderComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> CanLend<'b>,
    __Context__: CanOffer,
{}
impl<__Context__, __Components__, __Path__> Lender<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanLend<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Lender<__Context__>,
{
    fn offer(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Lender<__Context__>>::offer(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LenderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanLend<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LenderComponent, __Context__, ()> + Lender<__Context__>,
{}
impl<__Context__> Lender<__Context__> for OfferNothing {
    fn offer(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<LenderComponent, __Context__, ()> for OfferNothing {}
///Provider `OfferNothing` for [`Lender`].
pub struct OfferNothing;
fn main() {}
