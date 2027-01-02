//! A context that joins a namespace and opens a component that the namespace binds to a provider.
//!
//! `Base` maps `GreeterComponent` to `GreetHello`, and `App` redirects it with `open`. The direct
//! entry is the namespace's, so the `[CGP-E013]` marks the join and the `open`, and reads through
//! the join that the namespace maps the component to a provider.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E013

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new Base {
        GreeterComponent: GreetHello,
    }
}

pub struct App;

// MISTAKE: the joined namespace binds the component that the table opens.
delegate_components! {
    App {
        namespace Base;

        open GreeterComponent;
    }
}

fn main() {}
