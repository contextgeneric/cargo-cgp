#![feature(prelude_import)]
//! An ordinary trait with a general impl for a generic context and one for some instances of it.
//!
//! A context `App<Local, _>` has its own impl of each trait, which needs a `Printable` unit. The
//! general impl takes a `Copy` value, and `Local` is not one, so rustc accepts both. The two traits
//! differ in the order of their impls alone, and both blocks should name `Meter: Printable`. The
//! bound `Local: Copy` is no cause: with it, the two impls would overlap.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Printable {}
pub struct Local;
pub struct Meter;
pub struct App<Value, Unit> {
    pub value: Value,
    pub unit: Unit,
}
pub trait RenderOne {}
impl<Value: Copy, Unit> RenderOne for App<Value, Unit> {}
impl<Unit: Printable> RenderOne for App<Local, Unit> {}
pub trait RenderTwo {}
impl<Unit: Printable> RenderTwo for App<Local, Unit> {}
impl<Value: Copy, Unit> RenderTwo for App<Value, Unit> {}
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
impl<__Context__> Greeter<__Context__> for GreetRendered
where
    __Context__: RenderOne,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetRendered
where
    __Context__: RenderOne,
{}
///Provider `GreetRendered` for [`Greeter`].
pub struct GreetRendered;
pub trait CanStop {
    fn stop(&self);
}
impl<__Context__> CanStop for __Context__
where
    __Context__: Stopper<__Context__>,
{
    fn stop(&self) {
        <__Context__ as Stopper<__Context__>>::stop(self)
    }
}
///Provider trait for [`CanStop`]. A provider imports this trait's component key, [`StopperComponent`], beside it.
pub trait Stopper<__Context__>: IsProviderFor<StopperComponent, __Context__, ()> {
    fn stop(__context__: &__Context__);
}
impl<__Provider__, __Context__> Stopper<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<StopperComponent>
        + IsProviderFor<StopperComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        StopperComponent,
    >>::Delegate: Stopper<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            StopperComponent,
        >>::Delegate as Stopper<__Context__>>::stop(__context__)
    }
}
///Component marker for [`CanStop`].
pub struct StopperComponent;
impl<__Context__> Stopper<__Context__> for UseContext
where
    __Context__: CanStop,
{
    fn stop(__context__: &__Context__) {
        <__Context__ as CanStop>::stop(__context__)
    }
}
impl<__Context__> IsProviderFor<StopperComponent, __Context__, ()> for UseContext
where
    __Context__: CanStop,
{}
impl<__Context__, __Components__, __Path__> Stopper<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Stopper<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Stopper<__Context__>>::stop(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<StopperComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<StopperComponent, __Context__, ()>
        + Stopper<__Context__>,
{}
impl<__Context__> Stopper<__Context__> for StopRendered
where
    __Context__: RenderTwo,
{
    fn stop(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<StopperComponent, __Context__, ()> for StopRendered
where
    __Context__: RenderTwo,
{}
///Provider `StopRendered` for [`Stopper`].
pub struct StopRendered;
impl<Value, Unit> DelegateComponent<GreeterComponent> for App<Value, Unit> {
    type Delegate = GreetRendered;
}
impl<
    Value,
    Unit,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<Value, Unit>
where
    GreetRendered: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl<Value, Unit> DelegateComponent<StopperComponent> for App<Value, Unit> {
    type Delegate = StopRendered;
}
impl<
    Value,
    Unit,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StopperComponent, __Context__, __Params__> for App<Value, Unit>
where
    StopRendered: IsProviderFor<StopperComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App<Local, Meter> {}
impl __CheckApp<StopperComponent, ()> for App<Local, Meter> {}
fn main() {}
