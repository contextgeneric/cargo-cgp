//! Two `for` loops whose keys do not use the loop's variable, one of a generic type and one in a
//! namespace.
//!
//! `App`'s loop is keyed by `Wrap<U>`, which the `[CGP-E017]` names with its parameter. `Child`'s
//! loop is in a `cgp_namespace!` body, and the code names the namespace in place of a context.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017

use cgp::prelude::*;

pub struct First;

pub struct Wrap<T>(pub T);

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
    new TableA {
        String: First,
        GreeterComponent: GreetHello,
    }
}

pub struct App;

// MISTAKE: the key does not use `T`.
delegate_components! {
    App {
        for <T, Provider> in TableA {
            <U> Wrap<U>: Provider,
        }
    }
}

// MISTAKE: the key does not use `T`.
cgp_namespace! {
    new Child {
        for <T, Provider> in TableA {
            GreeterComponent: Provider,
        }
    }
}

fn main() {}
