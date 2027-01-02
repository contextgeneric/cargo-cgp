//! `for` loops with a first key of another kind before a key that skips the loop's variable.
//!
//! In `App`, the first key skips `T` too, and is a generic type, which the `[CGP-E017]` names with
//! its own parameter. In `Shop`, a checked loop, the first key uses `T`. In `Mall`, the later key
//! has a parameter of its own, which is used beside the skipped `T`. The code names the later key
//! of both.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017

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
    new TableA {
        GreeterComponent: GreetHello,
    }
}

pub struct Wrap<T>(pub T);

pub struct Left;
pub struct Right;

pub struct App;

// MISTAKE: neither key uses `T`.
delegate_components! {
    App {
        for <T, Provider> in TableA {
            <U> Wrap<U>: Provider,
            @app.Right: Provider,
        }
    }
}

pub struct Shop;

// MISTAKE: the second key does not use `T`.
delegate_and_check_components! {
    Shop {
        for <T, Provider> in TableA {
            @app.Left.T: Provider,
            @app.Right: Provider,
        }
    }
}

pub struct Mall;

// MISTAKE: the second key does not use `T`.
delegate_components! {
    Mall {
        for <T, Provider> in TableA {
            @app.Left.T: Provider,
            <U> @app.Right.U: Provider,
        }
    }
}

fn main() {}
