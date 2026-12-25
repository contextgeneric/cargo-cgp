//! A `cgp_namespace!` entry whose generic parameter neither its key nor its provider uses.
//!
//! The entry lowers to an impl of the namespace's lookup trait, which leaves `T` unconstrained, so
//! rustc rejects it with an `E0207`. The program has no `#[default_impl]`, but the tool reports the
//! entry as one, in a `[CGP-E018]` that says to change the provider's impl. The fix is to remove
//! `<T>` from the entry. `namespace_entry_generic` shows the `[CGP-E019]` of a parameter that the
//! provider uses.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E018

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
        <T> GreeterComponent: GreetHello,
    }
}

fn main() {}
