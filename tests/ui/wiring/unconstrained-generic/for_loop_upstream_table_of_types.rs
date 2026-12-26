//! A `for` loop over a namespace of another crate that has an entry for a type alone.
//!
//! The tool knows a namespace by an entry for a component or a path, which `TextNamespace` lacks.
//! The mistake is reported as the `[CGP-E019]` of an entry, whose help says to remove the loop's
//! variables.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E019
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
