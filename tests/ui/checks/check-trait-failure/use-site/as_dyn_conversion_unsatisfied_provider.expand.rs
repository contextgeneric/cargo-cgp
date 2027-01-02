#![feature(prelude_import)]
//! An `AsDyn::<NotifyByEmail>::new()` converted to the dyn type of a context that cannot satisfy
//! `NotifyByEmail`, without a `#[check_providers]` check.
//!
//! `AsDyn<P>` implements `DynNotifier<App>` only when `P: Notifier<App>`. `NotifyByEmail` reads an
//! `smtp_relay` field, which `App` lacks, so the coercion into the field's
//! `Arc<dyn DynNotifier<App>>` fails on that bound at the conversion. The tool keeps rustc's
//! `E0277` and rewrites only its symbols as `Symbol!`, so the missing field appears only in a
//! `help:` note on the provider, where `check_providers_unsatisfied_dyn_provider` reports it as the
//! root cause.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::sync::Arc;
use cgp::core::component::{AsDyn, UseDyn};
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
impl<__Context__> Notifier<__Context__> for NotifyByEmail
where
    __Context__: HasField<Symbol!("smtp_relay"), Value: ::core::convert::AsRef<str>>,
{
    fn notify(__context__: &__Context__, message: &str) -> String {
        let smtp_relay: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("smtp_relay")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("email via {0}: {1}", smtp_relay, message))
        })
    }
}
impl<__Context__> IsProviderFor<NotifierComponent, __Context__, ()> for NotifyByEmail
where
    __Context__: HasField<Symbol!("smtp_relay"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `NotifyByEmail` for [`Notifier`].
pub struct NotifyByEmail;
pub struct App {
    pub notifier: Arc<dyn DynNotifier<App>>,
}
impl HasField<Symbol!("notifier")> for App {
    type Value = Arc<dyn DynNotifier<App>>;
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
fn main() {
    let _app = App {
        notifier: Arc::new(AsDyn::<NotifyByEmail>::new()),
    };
}
