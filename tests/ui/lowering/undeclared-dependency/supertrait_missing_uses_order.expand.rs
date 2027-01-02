#![feature(prelude_import)]
//! Providers that declare none of the requirements that their components write in a `where` clause,
//! as a supertrait, and in `#[extend]`.
//!
//! `GreetHello` gets one `[CGP-E036]` that lists the bound of the `where` clause first, then the
//! supertrait, and the one of `#[extend]` last, which is the order of the generated provider trait.
//! `CanWave` writes `HasName` in all three places, and the message on `WaveHello` and its help name
//! it once.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub trait HasAge {
    fn age(&self) -> &u8;
}
impl<__Context__> HasAge for __Context__
where
    __Context__: HasField<Symbol!("age"), Value = u8>,
{
    fn age(&self) -> &u8 {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("age")>)
    }
}
pub trait HasTag {
    fn tag(&self) -> &u16;
}
impl<__Context__> HasTag for __Context__
where
    __Context__: HasField<Symbol!("tag"), Value = u16>,
{
    fn tag(&self) -> &u16 {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("tag")>)
    }
}
pub trait CanGreet: HasAge + HasName
where
    Self: HasTag,
{
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    Self: HasTag,
    __Context__: HasAge + HasName,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: HasTag,
    __Context__: HasAge + HasName,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: HasTag,
    __Context__: HasAge + HasName,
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
    __Context__: HasTag,
    __Context__: HasAge + HasName,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: HasTag,
    __Context__: HasAge + HasName,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasTag,
    __Context__: HasAge + HasName,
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
    __Context__: HasTag,
    __Context__: HasAge + HasName,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub trait CanWave: HasName + HasName
where
    Self: HasName,
{
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    Self: HasName,
    __Context__: HasName + HasName,
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()>
where
    __Context__: HasName,
    __Context__: HasName + HasName,
{
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Context__: HasName,
    __Context__: HasName + HasName,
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
    __Context__: HasName,
    __Context__: HasName + HasName,
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: HasName,
    __Context__: HasName + HasName,
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasName,
    __Context__: HasName + HasName,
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
    __Context__: HasName,
    __Context__: HasName + HasName,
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
