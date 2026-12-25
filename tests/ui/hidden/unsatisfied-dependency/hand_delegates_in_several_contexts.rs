//! Hand-written `DelegateComponent` impls without `IsProviderFor`, on several contexts.
//!
//! Each call fails with `[CGP-E128]`, and its `help` writes the entry for `delegate_components!`.
//! `App`'s names `GreetHi`, the delegate of its own impl for `GreeterComponent`, and neither
//! `Other`'s nor the one for `FarewellComponent`. `Every`'s impl covers each key, and its delegate
//! is named too. The `help` for `Service<u16>` names `GreetHello`, the delegate of `Service<u8>`,
//! which is wrong: the first matching impl on the struct `Service` is read, whatever its arguments.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E128

use std::marker::PhantomData;

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Farewell)]
pub trait CanFarewell {
    fn farewell(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_impl(new GreetHi)]
impl Greeter {
    fn greet(&self) -> String {
        "hi".to_owned()
    }
}

#[cgp_impl(new SayBye)]
impl Farewell {
    fn farewell(&self) -> String {
        "bye".to_owned()
    }
}

pub struct Other;

impl DelegateComponent<GreeterComponent> for Other {
    type Delegate = GreetHello;
}

pub struct App;

impl DelegateComponent<FarewellComponent> for App {
    type Delegate = SayBye;
}

impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHi;
}

pub struct Service<T>(pub PhantomData<T>);

impl DelegateComponent<GreeterComponent> for Service<u8> {
    type Delegate = GreetHello;
}

impl DelegateComponent<GreeterComponent> for Service<u16> {
    type Delegate = GreetHi;
}

pub struct Every;

impl<Key> DelegateComponent<Key> for Every {
    type Delegate = GreetHello;
}

fn main() {
    App.greet();
    Service::<u16>(PhantomData).greet();
    Every.greet();
}
