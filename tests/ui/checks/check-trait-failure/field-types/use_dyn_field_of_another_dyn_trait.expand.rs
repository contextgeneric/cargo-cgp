#![feature(prelude_import)]
//! A `UseDyn` entry whose field holds the dyn value of another component.
//!
//! `UseDyn<Symbol!("notifier")>` requires the field to dereference to a `DynNotifier<App>`, but
//! `App`'s `notifier` field holds a `Box<dyn DynGreeter<App>>`, the dyn-compatible trait of
//! `CanGreet`. `check_components!` on `NotifierComponent` fails on the `UseDyn` impl's bound
//! `dyn DynGreeter<App>: DynNotifier<App>`. The help says that the field must hold
//! `dyn DynNotifier<App>`, the trait `#[derive_dyn]` generates for `CanNotify`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDyn;
use cgp::prelude::*;
pub trait CanNotify {
    fn notify(&self, message: &str) -> String;
}
impl<__Context__> CanNotify for __Context__
where
    __Context__: Notifier<__Context__>,
{
    fn notify(&self, message: &str) -> String {
        <__Context__ as Notifier<__Context__>>::notify(self, message)
    }
}
///Provider trait for [`CanNotify`]. A provider imports this trait's component key, [`NotifierComponent`], beside it.
pub trait Notifier<__Context__>: IsProviderFor<NotifierComponent, __Context__, ()> {
    fn notify(__context__: &__Context__, message: &str) -> String;
}
impl<__Provider__, __Context__> Notifier<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NotifierComponent>
        + IsProviderFor<NotifierComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NotifierComponent,
    >>::Delegate: Notifier<__Context__>,
{
    fn notify(__context__: &__Context__, message: &str) -> String {
        <<__Provider__ as DelegateComponent<
            NotifierComponent,
        >>::Delegate as Notifier<__Context__>>::notify(__context__, message)
    }
}
///Component marker for [`CanNotify`].
pub struct NotifierComponent;
///Dyn-compatible trait for [`CanNotify`]. A context stores a value of it in a field and wires [`NotifierComponent`] to `UseDyn`.
pub trait DynNotifier<__Context__> {
    fn notify(&self, __context__: &__Context__, message: &str) -> String;
}
impl<__Context__, __Provider__> DynNotifier<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Notifier<__Context__>,
{
    fn notify(&self, __context__: &__Context__, message: &str) -> String {
        <__Provider__ as Notifier<__Context__>>::notify(__context__, message)
    }
}
impl<__Context__> Notifier<__Context__> for UseContext
where
    __Context__: CanNotify,
{
    fn notify(__context__: &__Context__, message: &str) -> String {
        <__Context__ as CanNotify>::notify(__context__, message)
    }
}
impl<__Context__> IsProviderFor<NotifierComponent, __Context__, ()> for UseContext
where
    __Context__: CanNotify,
{}
impl<__Context__, __Components__, __Path__> Notifier<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Notifier<__Context__>,
{
    fn notify(__context__: &__Context__, message: &str) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Notifier<__Context__>>::notify(__context__, message)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NotifierComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NotifierComponent, __Context__, ()>
        + Notifier<__Context__>,
{}
impl<__Context__, __Tag__, __Value__, __Dyn__> Notifier<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynNotifier<__Context__>,
{
    fn notify(__context__: &__Context__, message: &str) -> String {
        <__Dyn__ as DynNotifier<
            __Context__,
        >>::notify(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
            message,
        )
    }
}
impl<
    __Context__,
    __Tag__,
    __Value__,
    __Dyn__,
> IsProviderFor<NotifierComponent, __Context__, ()> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynNotifier<__Context__>,
{}
pub trait CanGreet {
    fn greet(&self, name: &str) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self, name: &str) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self, name)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__, name: &str) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__, name: &str) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, name)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
///Dyn-compatible trait for [`CanGreet`]. A context stores a value of it in a field and wires [`GreeterComponent`] to `UseDyn`.
pub trait DynGreeter<__Context__> {
    fn greet(&self, __context__: &__Context__, name: &str) -> String;
}
impl<__Context__, __Provider__> DynGreeter<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Greeter<__Context__>,
{
    fn greet(&self, __context__: &__Context__, name: &str) -> String {
        <__Provider__ as Greeter<__Context__>>::greet(__context__, name)
    }
}
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__, name: &str) -> String {
        <__Context__ as CanGreet>::greet(__context__, name)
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
    fn greet(__context__: &__Context__, name: &str) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, name)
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
impl<__Context__, __Tag__, __Value__, __Dyn__> Greeter<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{
    fn greet(__context__: &__Context__, name: &str) -> String {
        <__Dyn__ as DynGreeter<
            __Context__,
        >>::greet(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
            name,
        )
    }
}
impl<
    __Context__,
    __Tag__,
    __Value__,
    __Dyn__,
> IsProviderFor<GreeterComponent, __Context__, ()> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{}
pub struct App {
    pub notifier: Box<dyn DynGreeter<App>>,
}
impl HasField<Symbol!("notifier")> for App {
    type Value = Box<dyn DynGreeter<App>>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("notifier")>,
    ) -> &Self::Value {
        &self.notifier
    }
}
impl HasFieldMut<Symbol!("notifier")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("notifier")>,
    ) -> &mut Self::Value {
        &mut self.notifier
    }
}
impl DelegateComponent<NotifierComponent> for App {
    type Delegate = UseDyn<Symbol!("notifier")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<NotifierComponent, __Context__, __Params__> for App
where
    UseDyn<
        Symbol!("notifier"),
    >: IsProviderFor<NotifierComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<NotifierComponent, ()> for App {}
fn main() {}
