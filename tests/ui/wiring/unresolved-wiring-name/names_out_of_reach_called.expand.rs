#![feature(prelude_import)]
//! Names that the tool does not place in the wiring, on contexts that are then called.
//!
//! `Person` and `Robot` name a key and a provider through the module `parts`, which has neither.
//! `Crowd` misspells the provider inside `GreetTwice`. rustc's `E0425` on each has the edit that
//! repairs it. Each call also overflows (`E0275`), only because the entry has no key or no whole
//! provider. The tool does not know the entry of these names, so the overflows stay.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
    impl<__Context__, Inner> Greeter<__Context__> for GreetTwice<Inner>
    where
        Inner: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) {
            Inner::greet(__context__);
            Inner::greet(__context__);
        }
    }
    impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
    for GreetTwice<Inner>
    where
        Inner: IsProviderFor<GreeterComponent, __Context__, ()> + Greeter<__Context__>,
    {}
    ///Provider `GreetTwice` for [`Greeter`].
    pub struct GreetTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
}
use parts::{CanGreet, GreetHello, GreetTwice, GreeterComponent};
pub struct Person;
impl DelegateComponent<parts::GreeterComponet> for Person {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<parts::GreeterComponet, __Context__, __Params__> for Person
where
    GreetHello: IsProviderFor<parts::GreeterComponet, __Context__, __Params__>,
{}
pub struct Robot;
impl DelegateComponent<GreeterComponent> for Robot {
    type Delegate = parts::GreetHallo;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Robot
where
    parts::GreetHallo: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Crowd;
impl DelegateComponent<GreeterComponent> for Crowd {
    type Delegate = GreetTwice<GreetHallo>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Crowd
where
    GreetTwice<GreetHallo>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
fn main() {
    Person.greet();
    Robot.greet();
    Crowd.greet();
}
