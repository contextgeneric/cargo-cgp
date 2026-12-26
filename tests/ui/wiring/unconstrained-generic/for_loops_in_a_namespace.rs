//! `for` loops in `cgp_namespace!` bodies whose key skips the loop's variable.
//!
//! `[CGP-E017]` reads the loops in the wiring of a context alone, and `[CGP-E019]` leaves a loop's
//! own variable, so rustc's `E0207`s stay. The loop of `UsesVariable` uses its variable and is
//! right.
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

pub struct Left;
pub struct Right;

// MISTAKE: the key, a component, does not use `T`.
cgp_namespace! {
    new ByComponent {
        for <T, Provider> in TableA {
            GreeterComponent: Provider,
        }
    }
}

// MISTAKE: the second key, a path, does not use `T`.
cgp_namespace! {
    new ByPath: TableA {
        for <T, Provider> in TableA {
            @app.Left.T: Provider,
            @app.Right: Provider,
        }
    }
}

// MISTAKE: the key, a type, does not use `T`.
cgp_namespace! {
    new ByType {
        for <T, Provider> in TableA {
            String: Provider,
        }
    }
}

cgp_namespace! {
    new UsesVariable {
        for <T, Provider> in TableA {
            @app.Left.T: Provider,
        }
    }
}

fn main() {}
