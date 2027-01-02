//! Keys that are wired twice, where the name of a type starts with that of one of CGP's traits.
//!
//! An entry gives an impl of `DelegateComponent` and one of `IsProviderFor`, so a repeated key is
//! two errors, and the tool reports the first and drops the second. The context
//! `IsProviderForApp`, the key `IsProviderForKey`, and the key `DelegateComponentKey` of a
//! namespace put such a name into a message on another trait. Each of the three tables has one
//! repeated key, so each must show one conflict.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new GreetGoodbye)]
impl Greeter {
    fn greet(&self) {}
}

pub struct IsProviderForApp;

delegate_components! {
    IsProviderForApp {
        GreeterComponent: GreetHello,
        GreeterComponent: GreetGoodbye,
    }
}

pub struct IsProviderForKey;

pub struct App;

delegate_components! {
    App {
        IsProviderForKey: GreetHello,
        IsProviderForKey: GreetGoodbye,
    }
}

pub struct DelegateComponentKey;

cgp_namespace! {
    new AppNamespace {
        DelegateComponentKey: GreetHello,
        DelegateComponentKey: GreetGoodbye,
    }
}

fn main() {}
