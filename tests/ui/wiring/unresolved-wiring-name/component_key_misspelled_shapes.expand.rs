#![feature(prelude_import)]
//! Wiring keys close to the name of a component, in the places where the edit differs.
//!
//! `Person` misspells a component that is not in scope, and a macro of the program writes the
//! misspelled key of `Robot`. The edit alone would not repair the first, and an editor cannot make
//! the second, so the `[CGP-E042]` of each names the component in a help. The key of `Crowd` is the
//! name of a struct that is not imported, `parts::WelcomeComponent`, which only looks like
//! `WelcomerComponent`. The import that rustc suggests is its fix, so its `E0425` stays.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod parts {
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
    impl<__Context__> Greeter<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
    pub struct WelcomeComponent;
}
pub trait CanWelcome {
    fn welcome(&self);
}
impl<__Context__> CanWelcome for __Context__
where
    __Context__: Welcomer<__Context__>,
{
    fn welcome(&self) {
        <__Context__ as Welcomer<__Context__>>::welcome(self)
    }
}
///Provider trait for [`CanWelcome`]. A provider imports this trait's component key, [`WelcomerComponent`], beside it.
pub trait Welcomer<__Context__>: IsProviderFor<WelcomerComponent, __Context__, ()> {
    fn welcome(__context__: &__Context__);
}
impl<__Provider__, __Context__> Welcomer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WelcomerComponent>
        + IsProviderFor<WelcomerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        WelcomerComponent,
    >>::Delegate: Welcomer<__Context__>,
{
    fn welcome(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WelcomerComponent,
        >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
    }
}
///Component marker for [`CanWelcome`].
pub struct WelcomerComponent;
impl<__Context__> Welcomer<__Context__> for UseContext
where
    __Context__: CanWelcome,
{
    fn welcome(__context__: &__Context__) {
        <__Context__ as CanWelcome>::welcome(__context__)
    }
}
impl<__Context__> IsProviderFor<WelcomerComponent, __Context__, ()> for UseContext
where
    __Context__: CanWelcome,
{}
impl<__Context__, __Components__, __Path__> Welcomer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Welcomer<__Context__>,
{
    fn welcome(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WelcomerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WelcomerComponent, __Context__, ()>
        + Welcomer<__Context__>,
{}
impl<__Context__> Welcomer<__Context__> for WelcomeAll {
    fn welcome(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WelcomerComponent, __Context__, ()> for WelcomeAll {}
///Provider `WelcomeAll` for [`Welcomer`].
pub struct WelcomeAll;
pub struct Person;
impl DelegateComponent<GreeterComponet> for Person {
    type Delegate = parts::GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponet, __Context__, __Params__> for Person
where
    parts::GreetHello: IsProviderFor<GreeterComponet, __Context__, __Params__>,
{}
macro_rules! wire_welcome {
    ($context:ident) => {
        delegate_components! { $context { WelcomerComponet : WelcomeAll, } }
    };
}
pub struct Robot;
impl DelegateComponent<WelcomerComponet> for Robot {
    type Delegate = WelcomeAll;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WelcomerComponet, __Context__, __Params__> for Robot
where
    WelcomeAll: IsProviderFor<WelcomerComponet, __Context__, __Params__>,
{}
pub struct Crowd;
impl DelegateComponent<WelcomeComponent> for Crowd {
    type Delegate = WelcomeAll;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WelcomeComponent, __Context__, __Params__> for Crowd
where
    WelcomeAll: IsProviderFor<WelcomeComponent, __Context__, __Params__>,
{}
fn main() {}
