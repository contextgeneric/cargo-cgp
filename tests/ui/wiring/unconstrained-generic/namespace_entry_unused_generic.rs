//! A `cgp_namespace!` entry whose generic parameter neither its key nor its provider uses.
//!
//! The entry lowers to an impl of the namespace's lookup trait, which leaves `T` unconstrained, so
//! rustc rejects it with an `E0207`. A registration that a `#[default_impl]` writes has the same
//! form. The impl of its provider declares the parameter too, and no provider's impl declares this
//! one, so the tool reports an entry: the `[CGP-E019]` asks to remove `T`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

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
