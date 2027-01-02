#![feature(prelude_import)]
//! The program's own check traits, each implemented twice for one context.
//!
//! A check trait has `CanUseComponent` as a supertrait, as the ones that `check_components!`
//! generates have. No check table is at fault here, so each `E0119` between the two impls must stay
//! exactly as rustc prints it. The check trait of `App` has no parameters, where a generated one
//! takes the component and its parameters. The one of `Shop` takes both. A macro of the program's
//! own writes the impls for `Mall`, and one named `check_components!` those for `Kiosk`.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::CanUseComponent;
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct App;
pub struct Shop;
pub struct Mall;
pub struct Kiosk;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Shop {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Mall {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Kiosk {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Kiosk
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub trait CheckGreeter: CanUseComponent<GreeterComponent> {}
pub trait CheckComponent<Component, Params>: CanUseComponent<Component, Params> {}
impl CheckGreeter for App {}
impl CheckGreeter for App {}
impl CheckComponent<GreeterComponent, ()> for Shop {}
impl CheckComponent<GreeterComponent, ()> for Shop {}
macro_rules! check_greeter {
    ($($context:ty),*) => {
        $(impl CheckGreeter for $context {})*
    };
}
impl CheckGreeter for Mall {}
impl CheckGreeter for Mall {}
mod kiosk {
    use super::{CheckComponent, GreeterComponent, Kiosk};
    macro_rules! check_components {
        ($context:ty { $($component:ty),* }) => {
            $(impl CheckComponent <$component, () > for $context {})*
        };
    }
    impl CheckComponent<GreeterComponent, ()> for Kiosk {}
    impl CheckComponent<GreeterComponent, ()> for Kiosk {}
}
fn main() {}
