#![feature(prelude_import)]
//! A provider that pins a future with `pin!`, beside CGP code that has nothing to do with it.
//!
//! `pin!` expands to `super let`, which the parser of `cargo cgp expand` does not know. Only the
//! body that holds it may stay as the compiler prints it. The header of its method, the other
//! provider in the module, and the fields of `App` read in CGP's own notation.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::future::Future;
use core::pin::pin;
use cgp::prelude::*;
#[allow(async_fn_in_trait)]
pub trait CanFetch {
    async fn fetch(&self) -> u32;
}
impl<__Context__> CanFetch for __Context__
where
    __Context__: Fetcher<__Context__>,
{
    async fn fetch(&self) -> u32 {
        <__Context__ as Fetcher<__Context__>>::fetch(self).await
    }
}
///Provider trait for [`CanFetch`]. A provider imports this trait's component key, [`FetcherComponent`], beside it.
#[allow(async_fn_in_trait)]
pub trait Fetcher<__Context__>: IsProviderFor<FetcherComponent, __Context__, ()> {
    async fn fetch(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Fetcher<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FetcherComponent>
        + IsProviderFor<FetcherComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FetcherComponent,
    >>::Delegate: Fetcher<__Context__>,
{
    async fn fetch(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            FetcherComponent,
        >>::Delegate as Fetcher<__Context__>>::fetch(__context__)
            .await
    }
}
///Component marker for [`CanFetch`].
pub struct FetcherComponent;
impl<__Context__> Fetcher<__Context__> for UseContext
where
    __Context__: CanFetch,
{
    async fn fetch(__context__: &__Context__) -> u32 {
        <__Context__ as CanFetch>::fetch(__context__).await
    }
}
impl<__Context__> IsProviderFor<FetcherComponent, __Context__, ()> for UseContext
where
    __Context__: CanFetch,
{}
impl<__Context__, __Components__, __Path__> Fetcher<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Fetcher<__Context__>,
{
    async fn fetch(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Fetcher<__Context__>>::fetch(__context__)
            .await
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FetcherComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FetcherComponent, __Context__, ()>
        + Fetcher<__Context__>,
{}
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
pub async fn wait_for(future: core::pin::Pin<&mut impl Future<Output = u32>>) -> u32 {
    future.await
}
pub mod providers {
    use super::*;
    impl<__Context__> Fetcher<__Context__> for FetchPinned
    where
        CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u32>,
    {
        async fn fetch(__context__: &__Context__) -> u32 {
            let count: u32 = <CopyField as ValueGetter<
                __Context__,
                Symbol!("count"),
            >>::get_value(__context__, ::core::marker::PhantomData);
            let future = {
                super let mut pinned: ::core::pin::PinMacroHelper<_> =
                        ::core::pin::PinMacroHelper { value: async move { count } };
                    unsafe {
                        ::core::pin::pin_new_unchecked_in_helper(&mut pinned)
                    }
            };
            wait_for(future).await
        }
    }
    impl<__Context__> IsProviderFor<FetcherComponent, __Context__, ()> for FetchPinned
    where
        CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u32>,
    {}
    ///Provider `FetchPinned` for [`Fetcher`].
    pub struct FetchPinned;
    impl<__Context__> Greeter<__Context__> for GreetByName
    where
        __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    {
        fn greet(__context__: &__Context__) -> String {
            let name: &str = ::core::convert::AsRef::as_ref(
                HasField::get_field(
                    __context__,
                    ::core::marker::PhantomData::<Symbol!("name")>,
                ),
            );
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Hello, {0}!", name))
            })
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByName
    where
        __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    {}
    ///Provider `GreetByName` for [`Greeter`].
    pub struct GreetByName;
}
pub struct App {
    pub name: String,
    pub count: u32,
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
impl HasField<Symbol!("count")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &Self::Value {
        &self.count
    }
}
impl HasFieldMut<Symbol!("count")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &mut Self::Value {
        &mut self.count
    }
}
impl DelegateComponent<FetcherComponent> for App {
    type Delegate = providers::FetchPinned;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FetcherComponent, __Context__, __Params__> for App
where
    providers::FetchPinned: IsProviderFor<FetcherComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = providers::GreetByName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    providers::GreetByName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseApp<FetcherComponent, ()> for App {}
impl __CanUseApp<GreeterComponent, ()> for App {}
fn main() {}
