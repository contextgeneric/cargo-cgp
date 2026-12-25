//! An entry for every key that a program writes as an impl, beside an entry for one key.
//!
//! `impl<Key> DelegateComponent<Key> for App` maps every key to one provider, without the bound
//! that a `namespace` join has. Beside a redirect of `GreeterComponent`, in a context or in a
//! namespace, the tool names the component and the redirect's path. The impl looks no key up in a
//! namespace, so the tool reads no provider off it and gives no `help`. Beside a provider of
//! `GreeterComponent`, the message would name the namespace of the impl. It has none, so rustc's
//! `E0119` stays.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E013

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        open GreeterComponent;
    }
}

impl<Key> DelegateComponent<Key> for App {
    type Delegate = GreetHello;
}

pub struct Shop;

delegate_components! {
    Shop {
        GreeterComponent: GreetHello,
    }
}

impl<Key> DelegateComponent<Key> for Shop {
    type Delegate = GreetHello;
}

cgp_namespace! {
    new AppNamespace {
        GreeterComponent => @app.greeter,
    }
}

impl<Key, Table> AppNamespace<Table> for Key {
    type Delegate = GreetHello;
}

fn main() {}
