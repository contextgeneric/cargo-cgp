//! Two `for` loops whose keys do not use the loop's variable, of which `[CGP-E017]` cannot report
//! one.
//!
//! `App`'s loop is keyed by `Wrap<U>`, which the code names. `Child`'s loop is in a
//! `cgp_namespace!` body, and the code describes a loop in a context's wiring. An entry of a loop
//! is no entry with generic parameters of its own, so `[CGP-E019]` declines it too, and rustc's
//! `E0207`s stay.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
