#![feature(prelude_import)]
//! A `UseDyn<Symbol!("notifier")>` entry on a context that has no `notifier` field.
//!
//! `UseDyn` reads the dyn value from the field its tag names, so its provider impl requires
//! `App: HasField<Symbol!("notifier")>`. `App` declares only its `name`, so
//! `check_components!` on `NotifierComponent` fails on that bound.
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
pub struct App {
    pub name: String,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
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
