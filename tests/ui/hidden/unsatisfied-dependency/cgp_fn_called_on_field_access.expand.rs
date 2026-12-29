#![feature(prelude_import)]
//! The method of a `#[cgp_fn]` called on a field access, where the context wires a second component
//! that fails.
//!
//! `salute` needs `CanGreet`, whose provider reads the field `name`, which `App` lacks. The
//! provider of `CanStop` reads the missing field `reason`, and the program does not need it. The
//! call-site anchor does not type a field access. The use-site anchors read the notes of the error,
//! and `Salute` is no component. It is the trait that has the called method, so the block names it
//! and the field `name` alone.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
impl<__Context__> Greeter<__Context__> for GreetName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn greet(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetName` for [`Greeter`].
pub struct GreetName;
pub trait CanStop {
    fn stop(&self) -> String;
}
impl<__Context__> CanStop for __Context__
where
    __Context__: Stopper<__Context__>,
{
    fn stop(&self) -> String {
        <__Context__ as Stopper<__Context__>>::stop(self)
    }
}
///Provider trait for [`CanStop`]. A provider imports this trait's component key, [`StopperComponent`], beside it.
pub trait Stopper<__Context__>: IsProviderFor<StopperComponent, __Context__, ()> {
    fn stop(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Stopper<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<StopperComponent>
        + IsProviderFor<StopperComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        StopperComponent,
    >>::Delegate: Stopper<__Context__>,
{
    fn stop(__context__: &__Context__) -> String {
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
    fn stop(__context__: &__Context__) -> String {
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
    fn stop(__context__: &__Context__) -> String {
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
impl<__Context__> Stopper<__Context__> for StopForReason
where
    __Context__: HasField<Symbol!("reason"), Value: ::core::convert::AsRef<str>>,
{
    fn stop(__context__: &__Context__) -> String {
        let reason: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("reason")>,
            ),
        );
        reason.to_owned()
    }
}
impl<__Context__> IsProviderFor<StopperComponent, __Context__, ()> for StopForReason
where
    __Context__: HasField<Symbol!("reason"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `StopForReason` for [`Stopper`].
pub struct StopForReason;
///The trait for the `salute` operation.
pub trait Salute {
    ///The `salute` operation.
    fn salute(&self) -> String;
}
impl<__Context__> Salute for __Context__
where
    Self: CanGreet,
{
    fn salute(&self) -> String {
        self.greet()
    }
}
pub struct App {
    pub port: u16,
}
impl HasField<Symbol!("port")> for App {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<StopperComponent> for App {
    type Delegate = StopForReason;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StopperComponent, __Context__, __Params__> for App
where
    StopForReason: IsProviderFor<StopperComponent, __Context__, __Params__>,
{}
pub struct Holder {
    pub app: App,
}
pub fn run(holder: &Holder) -> String {
    holder.app.salute()
}
fn main() {}
