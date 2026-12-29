#![feature(prelude_import)]
//! Providers whose bounds name lifetimes, on types that lack the trait.
//!
//! Each headline names the bound as the provider's error does, with its lifetimes, and the note
//! does not repeat it. `Dynamic` shows the trait object without the `'static` that rustc adds, and
//! `Exported` keeps the path that the trait gives itself. The two components of `Pair` lack one
//! bound, so both name it.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Shown {}
pub trait ShownWith<'a> {}
#[diagnostic::on_unimplemented(
    message = "the trait bound `{Self}: export::Exportable` is not satisfied"
)]
pub trait Exportable {}
pub struct Wrap<'a, Value>(pub &'a Value);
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
pub trait CanNod {
    fn nod(&self);
}
impl<__Context__> CanNod for __Context__
where
    __Context__: Nodder<__Context__>,
{
    fn nod(&self) {
        <__Context__ as Nodder<__Context__>>::nod(self)
    }
}
///Provider trait for [`CanNod`]. A provider imports this trait's component key, [`NodderComponent`], beside it.
pub trait Nodder<__Context__>: IsProviderFor<NodderComponent, __Context__, ()> {
    fn nod(__context__: &__Context__);
}
impl<__Provider__, __Context__> Nodder<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NodderComponent>
        + IsProviderFor<NodderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<NodderComponent>>::Delegate: Nodder<__Context__>,
{
    fn nod(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            NodderComponent,
        >>::Delegate as Nodder<__Context__>>::nod(__context__)
    }
}
///Component marker for [`CanNod`].
pub struct NodderComponent;
impl<__Context__> Nodder<__Context__> for UseContext
where
    __Context__: CanNod,
{
    fn nod(__context__: &__Context__) {
        <__Context__ as CanNod>::nod(__context__)
    }
}
impl<__Context__> IsProviderFor<NodderComponent, __Context__, ()> for UseContext
where
    __Context__: CanNod,
{}
impl<__Context__, __Components__, __Path__> Nodder<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Nodder<__Context__>,
{
    fn nod(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Nodder<__Context__>>::nod(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NodderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NodderComponent, __Context__, ()> + Nodder<__Context__>,
{}
impl<__Context__, Value: 'static> Waver<__Context__> for WaveStatic<Value>
where
    &'static Value: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value: 'static> IsProviderFor<WaverComponent, __Context__, ()>
for WaveStatic<Value>
where
    &'static Value: Shown,
{}
///Provider `WaveStatic` for [`Waver`].
pub struct WaveStatic<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value: 'static> Waver<__Context__> for WaveWrap<Value>
where
    Wrap<'static, Value>: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value: 'static> IsProviderFor<WaverComponent, __Context__, ()>
for WaveWrap<Value>
where
    Wrap<'static, Value>: Shown,
{}
///Provider `WaveWrap` for [`Waver`].
pub struct WaveWrap<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value: 'static> Waver<__Context__> for WaveEveryWrap<Value>
where
    for<'x> Wrap<'x, Value>: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value: 'static> IsProviderFor<WaverComponent, __Context__, ()>
for WaveEveryWrap<Value>
where
    for<'x> Wrap<'x, Value>: Shown,
{}
///Provider `WaveEveryWrap` for [`Waver`].
pub struct WaveEveryWrap<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value> Waver<__Context__> for WaveEvery<Value>
where
    for<'x> &'x Value: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value> IsProviderFor<WaverComponent, __Context__, ()>
for WaveEvery<Value>
where
    for<'x> &'x Value: Shown,
{}
///Provider `WaveEvery` for [`Waver`].
pub struct WaveEvery<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value> Waver<__Context__> for WaveWith<Value>
where
    Value: ShownWith<'static>,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value> IsProviderFor<WaverComponent, __Context__, ()>
for WaveWith<Value>
where
    Value: ShownWith<'static>,
{}
///Provider `WaveWith` for [`Waver`].
pub struct WaveWith<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value: 'static> Waver<__Context__> for WaveDynamic<Value>
where
    Box<dyn Fn(Value) -> u8>: Shown,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value: 'static> IsProviderFor<WaverComponent, __Context__, ()>
for WaveDynamic<Value>
where
    Box<dyn Fn(Value) -> u8>: Shown,
{}
///Provider `WaveDynamic` for [`Waver`].
pub struct WaveDynamic<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value> Waver<__Context__> for WaveExported<Value>
where
    Value: Exportable,
{
    fn wave(__context__: &__Context__) {}
}
impl<__Context__, Value> IsProviderFor<WaverComponent, __Context__, ()>
for WaveExported<Value>
where
    Value: Exportable,
{}
///Provider `WaveExported` for [`Waver`].
pub struct WaveExported<Value>(pub ::core::marker::PhantomData<Value>);
impl<__Context__, Value: 'static> Nodder<__Context__> for NodStatic<Value>
where
    &'static Value: Shown,
{
    fn nod(__context__: &__Context__) {}
}
impl<__Context__, Value: 'static> IsProviderFor<NodderComponent, __Context__, ()>
for NodStatic<Value>
where
    &'static Value: Shown,
{}
///Provider `NodStatic` for [`Nodder`].
pub struct NodStatic<Value>(pub ::core::marker::PhantomData<Value>);
pub struct Static;
pub struct Wrapped;
pub struct EveryWrap;
pub struct Every;
pub struct With;
pub struct Dynamic;
pub struct Exported;
pub struct Pair;
impl DelegateComponent<WaverComponent> for Static {
    type Delegate = WaveStatic<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Static
where
    WaveStatic<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Wrapped {
    type Delegate = WaveWrap<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Wrapped
where
    WaveWrap<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for EveryWrap {
    type Delegate = WaveEveryWrap<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for EveryWrap
where
    WaveEveryWrap<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Every {
    type Delegate = WaveEvery<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Every
where
    WaveEvery<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for With {
    type Delegate = WaveWith<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for With
where
    WaveWith<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Dynamic {
    type Delegate = WaveDynamic<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Dynamic
where
    WaveDynamic<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Exported {
    type Delegate = WaveExported<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Exported
where
    WaveExported<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Pair {
    type Delegate = WaveStatic<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Pair
where
    WaveStatic<u8>: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<NodderComponent> for Pair {
    type Delegate = NodStatic<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<NodderComponent, __Context__, __Params__> for Pair
where
    NodStatic<u8>: IsProviderFor<NodderComponent, __Context__, __Params__>,
{}
trait __CheckStatic<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckStatic<WaverComponent, ()> for Static {}
trait __CheckWrapped<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckWrapped<WaverComponent, ()> for Wrapped {}
trait __CheckEveryWrap<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckEveryWrap<WaverComponent, ()> for EveryWrap {}
trait __CheckEvery<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckEvery<WaverComponent, ()> for Every {}
trait __CheckWith<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckWith<WaverComponent, ()> for With {}
trait __CheckDynamic<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckDynamic<WaverComponent, ()> for Dynamic {}
trait __CheckExported<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckExported<WaverComponent, ()> for Exported {}
trait __CheckPair<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckPair<WaverComponent, ()> for Pair {}
impl __CheckPair<NodderComponent, ()> for Pair {}
fn main() {}
