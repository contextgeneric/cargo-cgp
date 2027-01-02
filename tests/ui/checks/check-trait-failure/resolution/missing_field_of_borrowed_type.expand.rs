#![feature(prelude_import)]
//! A provider for a context with a lifetime, which requires a field that borrows for it.
//!
//! The tool names the missing field `note`. It has no help that adds the field, since the tool
//! knows the type without its lifetime, as `&str`, and a struct has to name it: `note: &'a str`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasField;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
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
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
pub struct GreetWithNote;
impl<'a> Greeter<View<'a>> for GreetWithNote
where
    View<'a>: HasField<Symbol!("note"), Value = &'a str>,
{
    fn greet(_context: &View<'a>) {}
}
impl<'a> IsProviderFor<GreeterComponent, View<'a>, ()> for GreetWithNote
where
    View<'a>: HasField<Symbol!("note"), Value = &'a str>,
{}
pub struct View<'a> {
    pub text: &'a str,
}
impl<'a> HasField<Symbol!("text")> for View<'a> {
    type Value = &'a str;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("text")>,
    ) -> &Self::Value {
        &self.text
    }
}
impl<'a> HasFieldMut<Symbol!("text")> for View<'a> {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("text")>,
    ) -> &mut Self::Value {
        &mut self.text
    }
}
impl<'a> DelegateComponent<GreeterComponent> for View<'a> {
    type Delegate = GreetWithNote;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for View<'a>
where
    GreetWithNote: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckView<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CheckView<GreeterComponent, ()> for View<'a> {}
fn main() {}
