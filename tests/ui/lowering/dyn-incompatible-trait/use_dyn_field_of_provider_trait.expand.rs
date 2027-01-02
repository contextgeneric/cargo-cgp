#![feature(prelude_import)]
//! A `UseDyn` field that holds the provider trait instead of the trait `#[derive_dyn]` generates.
//!
//! `App`'s `greeter` field holds `Arc<dyn Greeter<App>>`. `Greeter`'s method takes its context as
//! an argument rather than a receiver, so the trait is not dyn compatible. rustc reports `E0038`
//! twice, each with a suggestion to give `greet` a `&self` argument, which does not compile. The
//! tool keeps both errors before its own error for the `UseDyn` bound
//! `dyn Greeter<App>: DynGreeter<App>`. That error's help says that the field must hold
//! `dyn DynGreeter<App>`, the trait `#[derive_dyn]` generates for `CanGreet`.
//!
//! CGP error class: dyn-incompatible generated trait (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/dyn-incompatible-trait.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::sync::Arc;
use cgp::core::component::UseDyn;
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
///Dyn-compatible trait for [`CanGreet`]. A context stores a value of it in a field and wires [`GreeterComponent`] to `UseDyn`.
pub trait DynGreeter<__Context__> {
    fn greet(&self, __context__: &__Context__) -> String;
}
impl<__Context__, __Provider__> DynGreeter<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Greeter<__Context__>,
{
    fn greet(&self, __context__: &__Context__) -> String {
        <__Provider__ as Greeter<__Context__>>::greet(__context__)
    }
}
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
impl<__Context__, __Tag__, __Value__, __Dyn__> Greeter<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <__Dyn__ as DynGreeter<
            __Context__,
        >>::greet(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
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
    pub greeter: Arc<dyn Greeter<App>>,
}
impl HasField<Symbol!("greeter")> for App {
    type Value = Arc<dyn Greeter<App>>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("greeter")>,
    ) -> &Self::Value {
        &self.greeter
    }
}
impl HasFieldMut<Symbol!("greeter")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("greeter")>,
    ) -> &mut Self::Value {
        &mut self.greeter
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = UseDyn<Symbol!("greeter")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    UseDyn<Symbol!("greeter")>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
