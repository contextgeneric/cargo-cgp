#![feature(prelude_import)]
//! Two conflicting entries that a macro of the program writes at one place.
//!
//! rustc puts both of its labels on the caret then. The tool takes the two entries there that
//! overlap, and drops the second `E0119`, on their `IsProviderFor` impls. For a provider that the
//! macro implements twice, rustc's error on the provider trait stays, and only the one on
//! `IsProviderFor` is dropped.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
impl<__Context__> Greeter<__Context__> for GreetBye {
    fn greet(__context__: &__Context__) -> String {
        "bye".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBye {}
///Provider `GreetBye` for [`Greeter`].
pub struct GreetBye;
macro_rules! wire {
    ($($context:tt)*) => {
        delegate_components! { $($context)* { GreeterComponent : GreetHello, } }
    };
}
pub struct Shop;
pub struct App<T>(pub T);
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
impl DelegateComponent<GreeterComponent> for App<u8> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<u8>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl<T> DelegateComponent<GreeterComponent> for App<Vec<T>> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<Vec<T>>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App<Vec<u8>> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<Vec<u8>>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
macro_rules! wire_key_twice {
    ($key:ident) => {
        delegate_components! { Mall { $key : GreetHello, $key : GreetBye, } }
    };
}
pub struct Mall;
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
impl DelegateComponent<GreeterComponent> for Mall {
    type Delegate = GreetBye;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    GreetBye: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
macro_rules! redirect {
    ($context:ident, $path:ident) => {
        delegate_components! { $context { GreeterComponent => @ app.$path, } }
    };
}
pub struct Park;
impl DelegateComponent<GreeterComponent> for Park {
    type Delegate = RedirectLookup<Park, Path!(@app.first)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Park
where
    RedirectLookup<
        Park,
        Path!(@app.first),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Park {
    type Delegate = RedirectLookup<Park, Path!(@app.second)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Park
where
    RedirectLookup<
        Park,
        Path!(@app.second),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
macro_rules! provide {
    ($provider:ident) => {
        #[cgp_impl($provider)] impl Greeter { fn greet(& self) -> String { "provided"
        .to_owned() } }
    };
}
pub struct GreetTwice;
impl<__Context__> Greeter<__Context__> for GreetTwice {
    fn greet(__context__: &__Context__) -> String {
        "provided".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetTwice {}
impl<__Context__> Greeter<__Context__> for GreetTwice {
    fn greet(__context__: &__Context__) -> String {
        "provided".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetTwice {}
fn main() {}
