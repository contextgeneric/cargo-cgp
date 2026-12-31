#![feature(prelude_import)]
//! A call that needs a context over every lifetime, where that context lacks a field.
//!
//! `need` requires `for<'a> View<'a>: CanGreet`, and the provider that `View` wires reads a field
//! `count`, which `View` does not have. The tool names the missing field. Its chain goes from
//! `View` to the provider that `View` wires, without a step for the wiring itself.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
impl<__Context__> Greeter<__Context__> for GreetCount
where
    __Context__: HasField<Symbol!("count"), Value = u32>,
{
    fn greet(__context__: &__Context__) {
        let count: &u32 = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        let _ = count;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetCount
where
    __Context__: HasField<Symbol!("count"), Value = u32>,
{}
///Provider `GreetCount` for [`Greeter`].
pub struct GreetCount;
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
    type Delegate = GreetCount;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for View<'a>
where
    GreetCount: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn need<T>(_value: T)
where
    for<'a> View<'a>: CanGreet,
{}
pub fn run() {
    need(1_u8);
}
fn main() {}
