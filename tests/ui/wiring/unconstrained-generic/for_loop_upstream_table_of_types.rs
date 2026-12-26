//! A `for` loop over a namespace of another crate that has an entry for a type alone.
//!
//! The compiler keeps which macro wrote `TextNamespace` with the crate, so the tool knows it as a
//! namespace, and the loop gets its `[CGP-E017]`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017
//@aux-build: cgp-test-crate-a

use cgp::prelude::*;
use cgp_test_crate_a::TextNamespace;

pub struct Greeting;

pub struct App;

// MISTAKE: the key does not use `T`.
delegate_components! {
    App {
        for <T, Provider> in TextNamespace {
            @app.Greeting: Provider,
        }
    }
}

fn main() {}
