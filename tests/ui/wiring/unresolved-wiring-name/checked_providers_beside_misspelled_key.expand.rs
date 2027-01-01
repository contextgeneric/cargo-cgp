#![feature(prelude_import)]
//! A `#[check_providers]` check of two components, one of which requires a component with a
//! misspelled key.
//!
//! The output must show the error on the key alone. `GreetAndPart` is right for both components.
//! The overflow is on the entry of `ParterComponent`, and it only follows from the key. Both
//! entries are at one place, so the tool has to find the one that the overflow is about.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
impl<__Context__> Waver<__Context__> for WaveHand {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveHand {}
///Provider `WaveHand` for [`Waver`].
pub struct WaveHand;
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
pub trait CanPart {
    fn part(&self);
}
impl<__Context__> CanPart for __Context__
where
    __Context__: Parter<__Context__>,
{
    fn part(&self) {
        <__Context__ as Parter<__Context__>>::part(self)
    }
}
///Provider trait for [`CanPart`]. A provider imports this trait's component key, [`ParterComponent`], beside it.
pub trait Parter<__Context__>: IsProviderFor<ParterComponent, __Context__, ()> {
    fn part(__context__: &__Context__);
}
impl<__Provider__, __Context__> Parter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ParterComponent>
        + IsProviderFor<ParterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ParterComponent>>::Delegate: Parter<__Context__>,
{
    fn part(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ParterComponent,
        >>::Delegate as Parter<__Context__>>::part(__context__)
    }
}
///Component marker for [`CanPart`].
pub struct ParterComponent;
impl<__Context__> Parter<__Context__> for UseContext
where
    __Context__: CanPart,
{
    fn part(__context__: &__Context__) {
        <__Context__ as CanPart>::part(__context__)
    }
}
impl<__Context__> IsProviderFor<ParterComponent, __Context__, ()> for UseContext
where
    __Context__: CanPart,
{}
impl<__Context__, __Components__, __Path__> Parter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Parter<__Context__>,
{
    fn part(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Parter<__Context__>>::part(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ParterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ParterComponent, __Context__, ()> + Parter<__Context__>,
{}
pub struct GreetAndPart;
impl<__Context__> Greeter<__Context__> for GreetAndPart {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetAndPart {}
impl<__Context__> Parter<__Context__> for GreetAndPart
where
    __Context__: CanWave,
{
    fn part(__context__: &__Context__) {
        __context__.wave();
    }
}
impl<__Context__> IsProviderFor<ParterComponent, __Context__, ()> for GreetAndPart
where
    __Context__: CanWave,
{}
pub struct App;
impl DelegateComponent<WaverComponen> for App {
    type Delegate = WaveHand;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponen, __Context__, __Params__> for App
where
    WaveHand: IsProviderFor<WaverComponen, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetAndPart;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetAndPart: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ParterComponent> for App {
    type Delegate = GreetAndPart;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ParterComponent, __Context__, __Params__> for App
where
    GreetAndPart: IsProviderFor<ParterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckApp<GreeterComponent, App, ()> for GreetAndPart {}
impl __CheckApp<ParterComponent, App, ()> for GreetAndPart {}
fn main() {}
