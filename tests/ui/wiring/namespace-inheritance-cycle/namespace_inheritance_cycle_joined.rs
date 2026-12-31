//! A context joins one of two namespaces that inherit from each other, and is checked.
//!
//! The pinned nightly accepts the two definitions, as `namespace_inheritance_cycle.rs` shows. The
//! check then fails, since the lookup of the component goes around the two namespaces without an
//! end. The headline is right, but nothing names the namespaces. The help asks for another
//! provider, while the context names none, and the fix is to remove one of the two parents.
//!
//! CGP error class: namespace inheritance cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-inheritance-cycle.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

cgp_namespace! {
    new NamespaceA: NamespaceB {}
}

cgp_namespace! {
    new NamespaceB: NamespaceA {}
}

pub struct App;

delegate_components! {
    App {
        namespace NamespaceA;
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
