#![feature(prelude_import)]
//! A field read through `#[implicit(CloneField)]` whose type is not `Clone`.
//!
//! `#[implicit(CloneField)] handle: Handle` reads the `handle` field through
//! `CloneField<UseContext>`, whose `ValueGetter` impl requires the field's type to be `Clone`.
//! `Handle` is not `Clone`, so the provider check fails at `CloneField`'s impl. The tool names the
//! `Handle: Clone` bound below that impl's `ValueGetter` hop, as `[CGP-E117]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::CloneField;
use cgp::prelude::*;
pub struct Handle;
pub trait CanOpen {
    fn open(&self) -> bool;
}
impl<__Context__> CanOpen for __Context__
where
    __Context__: Opener<__Context__>,
{
    fn open(&self) -> bool {
        <__Context__ as Opener<__Context__>>::open(self)
    }
}
///Provider trait for [`CanOpen`]. A provider imports this trait's component key, [`OpenerComponent`], beside it.
pub trait Opener<__Context__>: IsProviderFor<OpenerComponent, __Context__, ()> {
    fn open(__context__: &__Context__) -> bool;
}
impl<__Provider__, __Context__> Opener<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<OpenerComponent>
        + IsProviderFor<OpenerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<OpenerComponent>>::Delegate: Opener<__Context__>,
{
    fn open(__context__: &__Context__) -> bool {
        <<__Provider__ as DelegateComponent<
            OpenerComponent,
        >>::Delegate as Opener<__Context__>>::open(__context__)
    }
}
///Component marker for [`CanOpen`].
pub struct OpenerComponent;
impl<__Context__> Opener<__Context__> for UseContext
where
    __Context__: CanOpen,
{
    fn open(__context__: &__Context__) -> bool {
        <__Context__ as CanOpen>::open(__context__)
    }
}
impl<__Context__> IsProviderFor<OpenerComponent, __Context__, ()> for UseContext
where
    __Context__: CanOpen,
{}
impl<__Context__, __Components__, __Path__> Opener<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Opener<__Context__>,
{
    fn open(__context__: &__Context__) -> bool {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Opener<__Context__>>::open(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<OpenerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<OpenerComponent, __Context__, ()> + Opener<__Context__>,
{}
impl<__Context__> Opener<__Context__> for OpenCloned
where
    CloneField: ValueGetter<__Context__, Symbol!("handle"), Value = Handle>,
{
    fn open(__context__: &__Context__) -> bool {
        let handle: Handle = <CloneField as ValueGetter<
            __Context__,
            Symbol!("handle"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let _ = handle;
        true
    }
}
impl<__Context__> IsProviderFor<OpenerComponent, __Context__, ()> for OpenCloned
where
    CloneField: ValueGetter<__Context__, Symbol!("handle"), Value = Handle>,
{}
///Provider `OpenCloned` for [`Opener`].
pub struct OpenCloned;
pub struct App {
    pub handle: Handle,
}
impl HasField<Symbol!("handle")> for App {
    type Value = Handle;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("handle")>,
    ) -> &Self::Value {
        &self.handle
    }
}
impl HasFieldMut<Symbol!("handle")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("handle")>,
    ) -> &mut Self::Value {
        &mut self.handle
    }
}
impl DelegateComponent<OpenerComponent> for App {
    type Delegate = OpenCloned;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<OpenerComponent, __Context__, __Params__> for App
where
    OpenCloned: IsProviderFor<OpenerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<OpenerComponent, ()> for App {}
fn main() {}
