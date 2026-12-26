//! A consumer method called on a context that wires nothing, where the provider trait is not
//! imported.
//!
//! The component `Greeter` is not wired on `App`. The tool keeps rustc's error, which asks to
//! implement `Greeter`. With `Greeter` in scope, the same call gets a `[CGP-E001]` that names the
//! missing wiring.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: none

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub struct App;

fn main() {
    use greeting::CanGreet;

    App.greet();
}
