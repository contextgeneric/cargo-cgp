#![feature(prelude_import)]
//! A bare owned `#[implicit]` `Option<String>` argument read through `CopyField`.
//!
//! A bare owned implicit argument reads through `CopyField`, which requires the field's type to be
//! `Copy`. `Option<String>` is `Copy` only when `String` is. The provider check therefore fails at
//! `CopyField`'s impl. The tool leads with `[CGP-E131]` on the field `nick`, whose type
//! `Option<String>` is not `Copy`. Its help says to borrow the field as `nick: Option<&str>`, or to
//! clone it with `#[implicit(CloneField)]` and the import.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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
impl<__Context__> Greeter<__Context__> for GreetNick
where
    CopyField: ValueGetter<__Context__, Symbol!("nick"), Value = Option<String>>,
{
    fn greet(__context__: &__Context__) -> String {
        let nick: Option<String> = <CopyField as ValueGetter<
            __Context__,
            Symbol!("nick"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        nick.unwrap_or_default()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetNick
where
    CopyField: ValueGetter<__Context__, Symbol!("nick"), Value = Option<String>>,
{}
///Provider `GreetNick` for [`Greeter`].
pub struct GreetNick;
pub struct App {
    pub nick: Option<String>,
}
impl HasField<Symbol!("nick")> for App {
    type Value = Option<String>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("nick")>,
    ) -> &Self::Value {
        &self.nick
    }
}
impl HasFieldMut<Symbol!("nick")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("nick")>,
    ) -> &mut Self::Value {
        &mut self.nick
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetNick;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetNick: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
