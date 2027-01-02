//! Two `for` loops whose keys do not use the loop's variable, one keyed by a component and one by a
//! type.
//!
//! Each becomes one `[CGP-E017]` that names its key, as for the path key of
//! [for_loop_key_without_var.rs](for_loop_key_without_var.rs).
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017

use cgp::prelude::*;

pub struct First;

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

// MISTAKE: the key is the component, and not `T`.
delegate_components! {
    App {
        for <T, Provider> in TableA {
            GreeterComponent: Provider,
        }
    }
}

pub struct Shop;

// MISTAKE: the key is `String`, and not `T`.
delegate_components! {
    Shop {
        for <T, Provider> in TableA {
            String: Provider,
        }
    }
}

fn main() {}
