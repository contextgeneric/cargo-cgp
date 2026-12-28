#![feature(prelude_import)]
//! Two providers that need each other, one of which also reads a field of another type.
//!
//! `GreetByName` needs `CanDescribe`, and `DescribeByGreeting` needs `CanGreet`, so the wiring
//! loops. `GreetByName` also reads `volume` as a `u8`, which `App` declares as an `f32`. rustc
//! reports the field, and so does the tool, which cuts the loop beside it.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
pub trait CanDescribe {
    fn describe(&self) -> String;
}
impl<__Context__> CanDescribe for __Context__
where
    __Context__: Describer<__Context__>,
{
    fn describe(&self) -> String {
        <__Context__ as Describer<__Context__>>::describe(self)
    }
}
///Provider trait for [`CanDescribe`]. A provider imports this trait's component key, [`DescriberComponent`], beside it.
pub trait Describer<__Context__>: IsProviderFor<DescriberComponent, __Context__, ()> {
    fn describe(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Describer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DescriberComponent>
        + IsProviderFor<DescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DescriberComponent,
    >>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            DescriberComponent,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
///Component marker for [`CanDescribe`].
pub struct DescriberComponent;
impl<__Context__> Describer<__Context__> for UseContext
where
    __Context__: CanDescribe,
{
    fn describe(__context__: &__Context__) -> String {
        <__Context__ as CanDescribe>::describe(__context__)
    }
}
impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()> for UseContext
where
    __Context__: CanDescribe,
{}
impl<__Context__, __Components__, __Path__> Describer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<DescriberComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<DescriberComponent, __Context__, ()>
        + Describer<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetByName
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
    __Context__: CanDescribe,
{
    fn greet(__context__: &__Context__) -> String {
        let volume: u8 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("volume"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        ::alloc::__export::must_use({
            ::alloc::fmt::format(
                format_args!("{0} at {1}", __context__.describe(), volume),
            )
        })
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByName
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
    __Context__: CanDescribe,
{}
///Provider `GreetByName` for [`Greeter`].
pub struct GreetByName;
impl<__Context__> Describer<__Context__> for DescribeByGreeting
where
    __Context__: CanGreet,
{
    fn describe(__context__: &__Context__) -> String {
        __context__.greet()
    }
}
impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()>
for DescribeByGreeting
where
    __Context__: CanGreet,
{}
///Provider `DescribeByGreeting` for [`Describer`].
pub struct DescribeByGreeting;
pub struct App {
    pub volume: f32,
}
impl HasField<Symbol!("volume")> for App {
    type Value = f32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("volume")>,
    ) -> &Self::Value {
        &self.volume
    }
}
impl HasFieldMut<Symbol!("volume")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("volume")>,
    ) -> &mut Self::Value {
        &mut self.volume
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetByName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetByName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<DescriberComponent> for App {
    type Delegate = DescribeByGreeting;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DescriberComponent, __Context__, __Params__> for App
where
    DescribeByGreeting: IsProviderFor<DescriberComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
