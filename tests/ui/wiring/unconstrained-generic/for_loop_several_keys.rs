//! `for` loops with several entries, some of whose keys skip the loop's variable.
//!
//! The entries of a loop share its variables, so the compiler's caret does not tell them apart. The
//! tool reads the first entry alone. In `Kiosk` that one skips `T`, and the `[CGP-E017]` names it.
//! In `Shop` that one uses `T`, so rustc's `E0207`s on the second entry stay. In `Mall` both skip
//! `T`, and the `[CGP-E017]` names the first.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

pub struct Left;
pub struct Right;

pub struct Kiosk;

// MISTAKE: the first key does not use `T`.
delegate_components! {
    Kiosk {
        for <T, Provider> in TableA {
            @app.Left: Provider,
            @app.Right.T: Provider,
        }
    }
}

pub struct Shop;

// MISTAKE: the second key does not use `T`.
delegate_components! {
    Shop {
        for <T, Provider> in TableA {
            @app.Left.T: Provider,
            @app.Right: Provider,
        }
    }
}

pub struct Mall;

// MISTAKE: neither key uses `T`.
delegate_components! {
    Mall {
        for <T, Provider> in TableA {
            @app.Left: Provider,
            @app.Right: Provider,
        }
    }
}

fn main() {}
