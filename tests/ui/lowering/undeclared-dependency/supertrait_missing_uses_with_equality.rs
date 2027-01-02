//! Providers of a component that fixes the context's error type,
//! `#[extend(HasErrorType<Error = String>)]`.
//!
//! `GreetHello` declares nothing, and its `[CGP-E036]` names the trait alone, without the `String`.
//! `GreetOther` follows such a help and imports the type. rustc then reports an `E0271` on the
//! equality, which the tool leaves.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[extend(HasErrorType<Error = String>)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new GreetOther)]
#[use_type(HasErrorType.Error)]
impl Greeter {
    fn greet(&self) {}
}

fn main() {}
