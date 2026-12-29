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
    async fn fetch(&self)
    -> u32;
}
impl<__Context__> CanFetch for __Context__ where
    __Context__: Fetcher<__Context__> {
    async fn fetch(&self) -> u32 {
        <__Context__ as Fetcher<__Context__>>::fetch(self).await
    }
}
#[doc =
"Provider trait for [`CanFetch`]. A provider imports this trait's component key, [`FetcherComponent`], beside it."]
#[allow(async_fn_in_trait)]
pub trait Fetcher<__Context__>: ::cgp::macro_prelude::IsProviderFor<FetcherComponent,
    __Context__, ()> {
    async fn fetch(__context__: &__Context__)
    -> u32;
}
impl<__Provider__, __Context__> Fetcher<__Context__> for __Provider__ where
    __Provider__: ::cgp::macro_prelude::DelegateComponent<FetcherComponent> +
    ::cgp::macro_prelude::IsProviderFor<FetcherComponent, __Context__, ()>,
    <__Provider__ as
    ::cgp::macro_prelude::DelegateComponent<FetcherComponent>>::Delegate: Fetcher<__Context__>
    {
    async fn fetch(__context__: &__Context__) -> u32 {
        <<__Provider__ as
                    ::cgp::macro_prelude::DelegateComponent<FetcherComponent>>::Delegate
                    as Fetcher<__Context__>>::fetch(__context__).await
    }
}
#[doc = "Component marker for [`CanFetch`]."]
pub struct FetcherComponent;
impl<__Context__> Fetcher<__Context__> for ::cgp::macro_prelude::UseContext
    where __Context__: CanFetch {
    async fn fetch(__context__: &__Context__) -> u32 {
        <__Context__ as CanFetch>::fetch(__context__).await
    }
}
impl<__Context__>
    ::cgp::macro_prelude::IsProviderFor<FetcherComponent, __Context__, ()> for
    ::cgp::macro_prelude::UseContext where __Context__: CanFetch {}
impl<__Context__, __Components__, __Path__> Fetcher<__Context__> for
    ::cgp::macro_prelude::RedirectLookup<__Components__, __Path__> where
    __Components__: ::cgp::macro_prelude::DelegateComponent<__Path__>,
    <__Components__ as
    ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate: Fetcher<__Context__>
    {
    async fn fetch(__context__: &__Context__) -> u32 {
        <<__Components__ as
                    ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate
                    as Fetcher<__Context__>>::fetch(__context__).await
    }
}
impl<__Context__, __Components__, __Path__>
    ::cgp::macro_prelude::IsProviderFor<FetcherComponent, __Context__, ()> for
    ::cgp::macro_prelude::RedirectLookup<__Components__, __Path__> where
    __Components__: ::cgp::macro_prelude::DelegateComponent<__Path__>,
    <__Components__ as
    ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate: ::cgp::macro_prelude::IsProviderFor<FetcherComponent,
    __Context__, ()> + Fetcher<__Context__> {}

pub trait CanGreet {
    fn greet(&self)
    -> String;
}
impl<__Context__> CanGreet for __Context__ where
    __Context__: Greeter<__Context__> {
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
#[doc =
"Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it."]
pub trait Greeter<__Context__>: ::cgp::macro_prelude::IsProviderFor<GreeterComponent,
    __Context__, ()> {
    fn greet(__context__: &__Context__)
    -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__ where
    __Provider__: ::cgp::macro_prelude::DelegateComponent<GreeterComponent> +
    ::cgp::macro_prelude::IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as
    ::cgp::macro_prelude::DelegateComponent<GreeterComponent>>::Delegate: Greeter<__Context__>
    {
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as
                ::cgp::macro_prelude::DelegateComponent<GreeterComponent>>::Delegate
                as Greeter<__Context__>>::greet(__context__)
    }
}
#[doc = "Component marker for [`CanGreet`]."]
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for ::cgp::macro_prelude::UseContext
    where __Context__: CanGreet {
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__>
    ::cgp::macro_prelude::IsProviderFor<GreeterComponent, __Context__, ()> for
    ::cgp::macro_prelude::UseContext where __Context__: CanGreet {}
impl<__Context__, __Components__, __Path__> Greeter<__Context__> for
    ::cgp::macro_prelude::RedirectLookup<__Components__, __Path__> where
    __Components__: ::cgp::macro_prelude::DelegateComponent<__Path__>,
    <__Components__ as
    ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>
    {
    fn greet(__context__: &__Context__) -> String {
        <<__Components__ as
                ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate
                as Greeter<__Context__>>::greet(__context__)
    }
}
impl<__Context__, __Components__, __Path__>
    ::cgp::macro_prelude::IsProviderFor<GreeterComponent, __Context__, ()> for
    ::cgp::macro_prelude::RedirectLookup<__Components__, __Path__> where
    __Components__: ::cgp::macro_prelude::DelegateComponent<__Path__>,
    <__Components__ as
    ::cgp::macro_prelude::DelegateComponent<__Path__>>::Delegate: ::cgp::macro_prelude::IsProviderFor<GreeterComponent,
    __Context__, ()> + Greeter<__Context__> {}

pub async fn wait_for(future: core::pin::Pin<&mut impl Future<Output = u32>>)
    -> u32 {
    future.await
}

pub mod providers {
    use super::*;

    impl<__Context__> Fetcher<__Context__> for FetchPinned where
        ::cgp::macro_prelude::CopyField: ::cgp::macro_prelude::ValueGetter<__Context__,
        ::cgp::macro_prelude::Symbol<5,
        ::cgp::macro_prelude::Chars<'c',
        ::cgp::macro_prelude::Chars<'o',
        ::cgp::macro_prelude::Chars<'u',
        ::cgp::macro_prelude::Chars<'n',
        ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>,
        Value = u32> {
        async fn fetch(__context__: &__Context__) -> u32 {
            let count: u32 =
                <::cgp::macro_prelude::CopyField as
                        ::cgp::macro_prelude::ValueGetter<__Context__,
                        ::cgp::macro_prelude::Symbol<5,
                        ::cgp::macro_prelude::Chars<'c',
                        ::cgp::macro_prelude::Chars<'o',
                        ::cgp::macro_prelude::Chars<'u',
                        ::cgp::macro_prelude::Chars<'n',
                        ::cgp::macro_prelude::Chars<'t',
                        ::cgp::macro_prelude::Nil>>>>>>>>::get_value(__context__,
                    ::core::marker::PhantomData);
            let future =



                {
                    super let mut pinned: ::core::pin::PinMacroHelper<_> =
                        ::core::pin::PinMacroHelper { value: async move { count } };
                    unsafe {
                        ::core::pin::pin_new_unchecked_in_helper(&mut pinned)
                    }
                };
            wait_for(future).await
        }
    }
    impl<__Context__>
        ::cgp::macro_prelude::IsProviderFor<FetcherComponent, __Context__, ()>
        for FetchPinned where
        ::cgp::macro_prelude::CopyField: ::cgp::macro_prelude::ValueGetter<__Context__,
        ::cgp::macro_prelude::Symbol<5,
        ::cgp::macro_prelude::Chars<'c',
        ::cgp::macro_prelude::Chars<'o',
        ::cgp::macro_prelude::Chars<'u',
        ::cgp::macro_prelude::Chars<'n',
        ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>,
        Value = u32> {}
    #[doc = "Provider `FetchPinned` for [`Fetcher`]."]
    pub struct FetchPinned;
    impl<__Context__> Greeter<__Context__> for GreetByName where
        __Context__: ::cgp::macro_prelude::HasField<::cgp::macro_prelude::Symbol<4,
        ::cgp::macro_prelude::Chars<'n',
        ::cgp::macro_prelude::Chars<'a',
        ::cgp::macro_prelude::Chars<'m',
        ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>, Value
        : ::core::convert::AsRef<str>> {
        fn greet(__context__: &__Context__) -> String {
            let name: &str =
                ::core::convert::AsRef::as_ref(::cgp::macro_prelude::HasField::get_field(__context__,
                        ::core::marker::PhantomData::<::cgp::macro_prelude::Symbol<4,
                            ::cgp::macro_prelude::Chars<'n',
                            ::cgp::macro_prelude::Chars<'a',
                            ::cgp::macro_prelude::Chars<'m',
                            ::cgp::macro_prelude::Chars<'e',
                            ::cgp::macro_prelude::Nil>>>>>>));
            ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Hello, {0}!", name))
                })
        }
    }
    impl<__Context__>
        ::cgp::macro_prelude::IsProviderFor<GreeterComponent, __Context__, ()>
        for GreetByName where
        __Context__: ::cgp::macro_prelude::HasField<::cgp::macro_prelude::Symbol<4,
        ::cgp::macro_prelude::Chars<'n',
        ::cgp::macro_prelude::Chars<'a',
        ::cgp::macro_prelude::Chars<'m',
        ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>, Value
        : ::core::convert::AsRef<str>> {}
    #[doc = "Provider `GreetByName` for [`Greeter`]."]
    pub struct GreetByName;
}
pub struct App {
    pub name: String,
    pub count: u32,
}
impl ::cgp::macro_prelude::HasField<::cgp::macro_prelude::Symbol<4,
    ::cgp::macro_prelude::Chars<'n',
    ::cgp::macro_prelude::Chars<'a',
    ::cgp::macro_prelude::Chars<'m',
    ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>> for App {
    type Value = String;
    fn get_field(&self,
        key:
            ::core::marker::PhantomData<::cgp::macro_prelude::Symbol<4,
            ::cgp::macro_prelude::Chars<'n',
            ::cgp::macro_prelude::Chars<'a',
            ::cgp::macro_prelude::Chars<'m',
            ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>>)
        -> &Self::Value {
        &self.name
    }
}
impl ::cgp::macro_prelude::HasFieldMut<::cgp::macro_prelude::Symbol<4,
    ::cgp::macro_prelude::Chars<'n',
    ::cgp::macro_prelude::Chars<'a',
    ::cgp::macro_prelude::Chars<'m',
    ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>> for App {
    fn get_field_mut(&mut self,
        key:
            ::core::marker::PhantomData<::cgp::macro_prelude::Symbol<4,
            ::cgp::macro_prelude::Chars<'n',
            ::cgp::macro_prelude::Chars<'a',
            ::cgp::macro_prelude::Chars<'m',
            ::cgp::macro_prelude::Chars<'e', ::cgp::macro_prelude::Nil>>>>>>)
        -> &mut Self::Value {
        &mut self.name
    }
}
impl ::cgp::macro_prelude::HasField<::cgp::macro_prelude::Symbol<5,
    ::cgp::macro_prelude::Chars<'c',
    ::cgp::macro_prelude::Chars<'o',
    ::cgp::macro_prelude::Chars<'u',
    ::cgp::macro_prelude::Chars<'n',
    ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>> for App
    {
    type Value = u32;
    fn get_field(&self,
        key:
            ::core::marker::PhantomData<::cgp::macro_prelude::Symbol<5,
            ::cgp::macro_prelude::Chars<'c',
            ::cgp::macro_prelude::Chars<'o',
            ::cgp::macro_prelude::Chars<'u',
            ::cgp::macro_prelude::Chars<'n',
            ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>>)
        -> &Self::Value {
        &self.count
    }
}
impl ::cgp::macro_prelude::HasFieldMut<::cgp::macro_prelude::Symbol<5,
    ::cgp::macro_prelude::Chars<'c',
    ::cgp::macro_prelude::Chars<'o',
    ::cgp::macro_prelude::Chars<'u',
    ::cgp::macro_prelude::Chars<'n',
    ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>> for App
    {
    fn get_field_mut(&mut self,
        key:
            ::core::marker::PhantomData<::cgp::macro_prelude::Symbol<5,
            ::cgp::macro_prelude::Chars<'c',
            ::cgp::macro_prelude::Chars<'o',
            ::cgp::macro_prelude::Chars<'u',
            ::cgp::macro_prelude::Chars<'n',
            ::cgp::macro_prelude::Chars<'t', ::cgp::macro_prelude::Nil>>>>>>>)
        -> &mut Self::Value {
        &mut self.count
    }
}
impl ::cgp::macro_prelude::DelegateComponent<FetcherComponent> for App {
    type Delegate = providers::FetchPinned;
}
impl<__Context__, __Params__: ?Sized>
    ::cgp::macro_prelude::IsProviderFor<FetcherComponent, __Context__,
    __Params__> for App where
    providers::FetchPinned: ::cgp::macro_prelude::IsProviderFor<FetcherComponent,
    __Context__, __Params__> {}
impl ::cgp::macro_prelude::DelegateComponent<GreeterComponent> for App {
    type Delegate = providers::GreetByName;
}
impl<__Context__, __Params__: ?Sized>
    ::cgp::macro_prelude::IsProviderFor<GreeterComponent, __Context__,
    __Params__> for App where
    providers::GreetByName: ::cgp::macro_prelude::IsProviderFor<GreeterComponent,
    __Context__, __Params__> {}
trait __CanUseApp<__Component__,
    __Params__: ?Sized>: ::cgp::macro_prelude::CanUseComponent<__Component__,
    __Params__> {}
impl __CanUseApp<FetcherComponent, ()> for App {}
impl __CanUseApp<GreeterComponent, ()> for App {}
fn main() {}
