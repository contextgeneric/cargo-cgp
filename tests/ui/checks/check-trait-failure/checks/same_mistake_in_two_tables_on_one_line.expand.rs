#![feature(prelude_import)]
//! The same mistake in two check tables on one line, beside an error that rustc repeats there.
//!
//! `NotAKey` is no component's key. rustc reports it for each parameter in each table, with one
//! headline, so all four of its errors on the line are one block. It has a caret in the first table
//! and marks the place in the second one. The third table is on a line of its own and gets its own
//! error.
//!
//! The other two entries of the line also share a headline, since both providers need
//! `String: Shown`. They check two components, so both of their errors must show.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Shown {}
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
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
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__, T: 'static> Greeter<__Context__> for GreetBy<T>
where
    T: Shown,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, T: 'static> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetBy<T>
where
    T: Shown,
{}
///Provider `GreetBy` for [`Greeter`].
pub struct GreetBy<T>(pub ::core::marker::PhantomData<T>);
pub trait CanWave {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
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
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
impl<__Context__, T: 'static> Waver<__Context__> for WaveBy<T>
where
    T: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, T: 'static> IsProviderFor<WaverComponent, __Context__, ()>
for WaveBy<T>
where
    T: Shown,
{}
///Provider `WaveBy` for [`Waver`].
pub struct WaveBy<T>(pub ::core::marker::PhantomData<T>);
pub struct NotAKey;
pub struct App;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetBy<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetBy<String>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for App {
    type Delegate = WaveBy<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for App
where
    WaveBy<String>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<NotAKey, u8> for App {}
impl __CheckApp<NotAKey, u16> for App {}
impl __CheckApp<GreeterComponent, ()> for App {}
trait Second<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl Second<NotAKey, u8> for App {}
impl Second<NotAKey, u16> for App {}
impl Second<WaverComponent, ()> for App {}
trait Third<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl Third<NotAKey, u8> for App {}
impl Third<NotAKey, u16> for App {}
fn main() {}
