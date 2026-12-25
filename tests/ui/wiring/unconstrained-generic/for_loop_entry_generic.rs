//! A `for` loop whose key uses the loop's variable, around an entry that binds a parameter of its
//! own.
//!
//! The key binds `T`, and the table's bound on `T` binds `Provider` where the entry uses it. So
//! `App`'s `[CGP-E019]` names `U` alone. `Shop` wires a fixed provider instead, so nothing binds
//! its `Provider`, and the `[CGP-E019]` names both.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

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

// MISTAKE: nothing uses `U`.
delegate_components! {
    App {
        for <T, Provider> in TableA {
            <U> @app.T: Provider,
        }
    }
}

pub struct Shop;

// MISTAKE: nothing uses `U` or `Provider`.
delegate_components! {
    Shop {
        for <T, Provider> in TableA {
            <U> @app.T: First,
        }
    }
}

fn main() {}
