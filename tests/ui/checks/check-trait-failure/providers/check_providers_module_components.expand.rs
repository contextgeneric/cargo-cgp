#![feature(prelude_import)]
//! `#[check_providers(GreetAndBye)]` over two components whose markers rustc names by their module.
//!
//! `legacy` declares two other types with the same names, so rustc writes the checked markers as
//! `greeting::GreeterComponent` and `greeting::FarewellComponent`. Both errors share the caret on
//! `GreetAndBye`. The tool reads each error's component from its message, in that longer spelling,
//! and gives each its own `[CGP-E002]` block: `Greeter` needs `name`, and `Farewell` needs `title`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod greeting {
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
    pub trait CanSayBye {
        fn bye(&self) -> String;
    }
    impl<__Context__> CanSayBye for __Context__
    where
        __Context__: Farewell<__Context__>,
    {
        fn bye(&self) -> String {
            <__Context__ as Farewell<__Context__>>::bye(self)
        }
    }
    ///Provider trait for [`CanSayBye`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
    pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
        fn bye(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<FarewellComponent>
            + IsProviderFor<FarewellComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate: Farewell<__Context__>,
    {
        fn bye(__context__: &__Context__) -> String {
            <<__Provider__ as DelegateComponent<
                FarewellComponent,
            >>::Delegate as Farewell<__Context__>>::bye(__context__)
        }
    }
    ///Component marker for [`CanSayBye`].
    pub struct FarewellComponent;
    impl<__Context__> Farewell<__Context__> for UseContext
    where
        __Context__: CanSayBye,
    {
        fn bye(__context__: &__Context__) -> String {
            <__Context__ as CanSayBye>::bye(__context__)
        }
    }
    impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
    where
        __Context__: CanSayBye,
    {}
    impl<__Context__, __Components__, __Path__> Farewell<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
    {
        fn bye(__context__: &__Context__) -> String {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Farewell<__Context__>>::bye(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<FarewellComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
            + Farewell<__Context__>,
    {}
}
pub mod legacy {
    pub struct GreeterComponent;
    pub struct FarewellComponent;
}
impl<__Context__> greeting::Greeter<__Context__> for GreetAndBye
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
            ::alloc::fmt::format(format_args!("hello {0}", name))
        })
    }
}
impl<__Context__> IsProviderFor<greeting::GreeterComponent, __Context__, ()>
for GreetAndBye
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetAndBye` for [`Greeter`](greeting::Greeter).
pub struct GreetAndBye;
impl<__Context__> greeting::Farewell<__Context__> for GreetAndBye
where
    __Context__: HasField<Symbol!("title"), Value: ::core::convert::AsRef<str>>,
{
    fn bye(__context__: &__Context__) -> String {
        let title: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("title")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("bye {0}", title))
        })
    }
}
impl<__Context__> IsProviderFor<greeting::FarewellComponent, __Context__, ()>
for GreetAndBye
where
    __Context__: HasField<Symbol!("title"), Value: ::core::convert::AsRef<str>>,
{}
pub struct App;
trait __CheckApp<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckApp<greeting::GreeterComponent, App, ()> for GreetAndBye {}
impl __CheckApp<greeting::FarewellComponent, App, ()> for GreetAndBye {}
fn main() {}
