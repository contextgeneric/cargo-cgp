#![feature(prelude_import)]
//! Providers whose components require a trait with a lifetime of the context, `CanBorrow<'a>` and
//! `for<'b> CanBorrow<'b>`.
//!
//! The tool reports each as `[CGP-E036]`. The help writes the lifetime of the first as the provider
//! names it, `'text`, and the second with its `for<'b>`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanBorrow<'a> {
    fn borrow_text(&self) -> &'a str;
}
pub trait CanGreet<'a>: CanBorrow<'a> {
    fn greet(&self, text: &'a str);
}
impl<'a, __Context__> CanGreet<'a> for __Context__
where
    __Context__: CanBorrow<'a>,
    __Context__: Greeter<'a, __Context__>,
{
    fn greet(&self, text: &'a str) {
        <__Context__ as Greeter<'a, __Context__>>::greet(self, text)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<
    'a,
    __Context__,
>: IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
where
    __Context__: CanBorrow<'a>,
{
    fn greet(__context__: &__Context__, text: &'a str);
}
impl<'a, __Provider__, __Context__> Greeter<'a, __Context__> for __Provider__
where
    __Context__: CanBorrow<'a>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<'a, __Context__>,
{
    fn greet(__context__: &__Context__, text: &'a str) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<'a, __Context__>>::greet(__context__, text)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<'a, __Context__> Greeter<'a, __Context__> for UseContext
where
    __Context__: CanBorrow<'a>,
    __Context__: CanGreet<'a>,
{
    fn greet(__context__: &__Context__, text: &'a str) {
        <__Context__ as CanGreet<'a>>::greet(__context__, text)
    }
}
impl<'a, __Context__> IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: CanBorrow<'a>,
    __Context__: CanGreet<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Greeter<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanBorrow<'a>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<'a, __Context__>,
{
    fn greet(__context__: &__Context__, text: &'a str) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<'a, __Context__>>::greet(__context__, text)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanBorrow<'a>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<'a, __Context__>,
{}
impl<'text, __Context__> Greeter<'text, __Context__> for GreetHello {
    fn greet(__context__: &__Context__, _text: &'text str) {}
}
impl<'text, __Context__> IsProviderFor<GreeterComponent, __Context__, (Life<'text>)>
for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub trait CanWave: for<'b> CanBorrow<'b> {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()>
where
    __Context__: for<'b> CanBorrow<'b>,
{
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Context__: for<'b> CanBorrow<'b>,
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
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> CanBorrow<'b>,
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanBorrow<'b>,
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
    __Context__: for<'b> CanBorrow<'b>,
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
fn main() {}
