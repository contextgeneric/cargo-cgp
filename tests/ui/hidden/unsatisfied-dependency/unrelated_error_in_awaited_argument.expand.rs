#![feature(prelude_import)]
//! A plain Rust error inside an argument of an awaited consumer method call whose wiring fails.
//!
//! `Person` is missing the `name` field `GreetHello` reads, so the async `person.greet(...)` fails.
//! Its argument passes an `Rc` to a `Send` bound, a separate mistake inside the awaited call. The
//! tool reports both, as plain `cargo check` does. Awaiting the call changes nothing: the call-site
//! anchor takes the call only for a primary span on the call, its method name, or a whole argument,
//! and the `Send` error's span lies strictly inside the argument `count(Rc::new(1))`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::rc::Rc;
use cgp::prelude::*;
#[allow(async_fn_in_trait)]
pub trait CanGreet {
    async fn greet(&self, times: u32) -> String;
}
#[allow(async_fn_in_trait)]
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    async fn greet(&self, times: u32) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self, times).await
    }
}
#[allow(async_fn_in_trait)]
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    async fn greet(__context__: &__Context__, times: u32) -> String;
}
#[allow(async_fn_in_trait)]
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    async fn greet(__context__: &__Context__, times: u32) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, times)
            .await
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
#[allow(async_fn_in_trait)]
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    async fn greet(__context__: &__Context__, times: u32) -> String {
        <__Context__ as CanGreet>::greet(__context__, times).await
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
#[allow(async_fn_in_trait)]
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    async fn greet(__context__: &__Context__, times: u32) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, times)
            .await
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
impl<__Context__> Greeter<__Context__> for GreetHello
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    async fn greet(__context__: &__Context__, times: u32) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0} x{1}", name, times))
        })
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct Person {
    pub age: u8,
}
impl HasField<Symbol!("age")> for Person {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for Person {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
}
impl DelegateComponent<GreeterComponent> for Person {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Person
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
fn count<T: Send>(_value: T) -> u32 {
    1
}
pub async fn run(person: &Person) -> String {
    person.greet(count(Rc::new(1))).await
}
fn main() {}
