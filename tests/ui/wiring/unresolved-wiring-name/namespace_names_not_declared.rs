//! Names that are not declared in the entries of a namespace.
//!
//! A `cgp_namespace!` entry is an impl of the namespace's own trait, and the tool reads the
//! position of a name from the entries of `delegate_components!` alone. The value `GreetHi`, the
//! key `MissingComponent`, and the path segment `Missing` therefore keep rustc's `E0425`, which
//! offers the provider trait `Greeter` for the value.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

cgp_namespace! {
    new AppNamespace {
        GreeterComponent: GreetHi,
        MissingComponent: GreetHello,
        @app.Missing: GreetHello,
    }
}

fn main() {}
