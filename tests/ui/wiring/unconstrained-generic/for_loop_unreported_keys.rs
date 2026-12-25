//! Two `for` loops whose keys do not use the loop's variable, and that `[CGP-E017]` cannot report.
//!
//! `App`'s loop is keyed by `Wrap<U>`, a type with an open parameter, which has no wording as a
//! key. `Child`'s loop is in a `cgp_namespace!` body, and the code describes a loop in a context's
//! wiring. An entry of a loop is no entry with generic parameters of its own, so `[CGP-E019]`
//! declines them too, and rustc's `E0207`s stay.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
