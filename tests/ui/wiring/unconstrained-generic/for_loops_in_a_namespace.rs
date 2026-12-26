//! `for` loops in `cgp_namespace!` bodies whose key skips the loop's variable.
//!
//! The key is a component, a path after one that uses the variable, and a type. Each `[CGP-E017]`
//! names the namespace that the loop is in. The loop of `UsesVariable` uses its variable and is
//! right.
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
