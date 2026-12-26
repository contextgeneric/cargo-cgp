//! `for` loops whose first key gives no report, before a key that skips the loop's variable.
//!
//! In `App`, the first key skips `T` too, and is a generic type, which has no wording. In `Shop`, a
//! checked loop, the first key uses `T`. In `Mall`, the later key has a parameter of its own, which
//! is used beside the skipped `T`. The tool reads the first entry alone, so rustc's `E0207`s stay.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
