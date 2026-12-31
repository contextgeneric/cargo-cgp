//! One of two namespaces that inherit from each other wires a component.
//!
//! The entry conflicts with the inheritance impl of its own namespace, because the compiler cannot
//! rule out that the parent has the key: that question leads back to the namespace itself. The
//! headline says that `NamespaceB` already covers the component, although no namespace but
//! `NamespaceA` names it, and nothing names the cycle.
//!
//! CGP error class: namespace inheritance cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-inheritance-cycle.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E011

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
    new NamespaceA: NamespaceB {
        GreeterComponent: GreetHello,
    }
}

cgp_namespace! {
    new NamespaceB: NamespaceA {}
}

fn main() {}
