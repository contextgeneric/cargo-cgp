#![feature(prelude_import)]
//! Errors on a bound with a lifetime that the declaration of the requirements leaves.
//!
//! The components require `for<'b> CanPair<'b, 'b>`, the trait for one lifetime twice, and
//! `CanBorrow<'static>`. A provider needs the first for two lifetimes, and the second for every
//! lifetime. Another one needs a second trait over every lifetime. A component requires a trait of
//! `&Self`, and a `#[cgp_fn]` has no component at all. rustc's error on each stays, since nothing
//! else would name it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanBorrow<'a> {}
pub trait CanLend<'a> {}
pub trait CanPair<'a, 'b> {}
pub struct Lent<T: ?Sized + for<'b> CanLend<'b>>(pub PhantomData<T>);
pub struct Always<T: for<'b> CanBorrow<'b>>(pub T);
pub struct Paired<T: for<'c, 'd> CanPair<'c, 'd>>(pub T);
pub trait CanGreet: for<'b> CanPair<'b, 'b> + CanBorrow<'static> {
    type Output;
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Context__: Greeter<__Context__>,
{
    type Output = <__Context__ as Greeter<__Context__>>::Output;
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
{
    type Output;
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate as Greeter<__Context__>>::Output;
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Context__: CanGreet,
{
    type Output = <__Context__ as CanGreet>::Output;
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Greeter<__Context__>>::Output;
    fn greet(__context__: &__Context__) {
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
    __Context__: for<'b> CanPair<'b, 'b> + CanBorrow<'static>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetPaired {
    type Output = Option<Paired<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetPaired {}
///Provider `GreetPaired` for [`Greeter`].
pub struct GreetPaired;
impl<__Context__> Greeter<__Context__> for GreetAlways {
    type Output = Option<Always<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetAlways {}
///Provider `GreetAlways` for [`Greeter`].
pub struct GreetAlways;
impl<__Context__> Greeter<__Context__> for GreetLent {
    type Output = Option<Lent<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetLent {}
///Provider `GreetLent` for [`Greeter`].
pub struct GreetLent;
pub trait CanWave
where
    for<'b> &'b Self: CanLend<'b>,
{
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    for<'b> &'b Self: CanLend<'b>,
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()>
where
    for<'b> &'b __Context__: CanLend<'b>,
{
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    for<'b> &'b __Context__: CanLend<'b>,
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaverComponent;
impl<__Context__> Waver<__Context__> for UseContext
where
    for<'b> &'b __Context__: CanLend<'b>,
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    for<'b> &'b __Context__: CanLend<'b>,
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    for<'b> &'b __Context__: CanLend<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    for<'b> &'b __Context__: CanLend<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
impl<__Context__> Waver<__Context__> for WaveHello {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveHello {}
///Provider `WaveHello` for [`Waver`].
pub struct WaveHello;
///The trait for the `hold` operation.
pub trait Hold {
    ///The `hold` operation.
    fn hold(&self, _lent: Lent<Self>);
}
impl<__Context__> Hold for __Context__ {
    fn hold(&self, _lent: Lent<Self>) {}
}
fn main() {}
