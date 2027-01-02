#![feature(prelude_import)]
//! A `CopyField` over `UseField`, reading a field that the argument does not name.
//!
//! `#[implicit(CopyField<UseField<Symbol!("full_name")>>)] name: String` copies the `full_name`
//! field, a `String`, so the provider check fails on `String: Copy`. The tool names that bound
//! through the getter's `ValueGetter`, whose type in the tree names the `full_name` field.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::{CopyField, UseField};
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
impl<__Context__> Greeter<__Context__> for GreetFullName
where
    CopyField<
        UseField<Symbol!("full_name")>,
    >: ValueGetter<__Context__, Symbol!("name"), Value = String>,
{
    fn greet(__context__: &__Context__) -> String {
        let name: String = <CopyField<
            UseField<Symbol!("full_name")>,
        > as ValueGetter<
            __Context__,
            Symbol!("name"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0}!", name))
        })
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetFullName
where
    CopyField<
        UseField<Symbol!("full_name")>,
    >: ValueGetter<__Context__, Symbol!("name"), Value = String>,
{}
///Provider `GreetFullName` for [`Greeter`].
pub struct GreetFullName;
pub struct App {
    pub full_name: String,
}
impl HasField<Symbol!("full_name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("full_name")>,
    ) -> &Self::Value {
        &self.full_name
    }
}
impl HasFieldMut<Symbol!("full_name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("full_name")>,
    ) -> &mut Self::Value {
        &mut self.full_name
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetFullName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetFullName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
